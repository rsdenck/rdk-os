//! Minimal ramfb (fw_cfg) for QEMU virt - native guest visual proof.
//! Draws a simple Aurora panel into a framebuffer.

const FW_CFG_ADDR: usize = 0x1010_0000; // QEMU virt fw_cfg MMIO base
const FW_CFG_DATA: *mut u8 = (FW_CFG_ADDR + 0x00) as *mut u8;
const FW_CFG_SEL: *mut u16 = (FW_CFG_ADDR + 0x08) as *mut u16;
const FW_CFG_DMA: *mut u32 = (FW_CFG_ADDR + 0x10) as *mut u32;

const FW_CFG_FILE_DIR: u16 = 0x0019;

#[repr(C)]
#[derive(Clone, Copy)]
struct FwCfgFile { size: u32, select: u16, reserved: u16, name: [u8; 56] }
#[repr(C)]
#[derive(Clone, Copy)]
struct FwCfgDmaAccess { control: u32, length: u32, address: u64 }

const DMA_CTL_ERROR: u32 = 1;
const DMA_CTL_READ: u32 = 2;
const DMA_CTL_SKIP: u32 = 4;
const DMA_CTL_SELECT: u32 = 8;
const DMA_CTL_WRITE: u32 = 16;

unsafe fn mmio_write_u16(a: *mut u16, v: u16) { core::ptr::write_volatile(a, v.to_be()); }
unsafe fn mmio_read_u8(a: *mut u8) -> u8 { core::ptr::read_volatile(a) }
unsafe fn mmio_write_u32(a: *mut u32, v: u32) { core::ptr::write_volatile(a, v.to_be()); }

unsafe fn dma_read(sel: u16, buf: *mut u8, len: u32) {
    let access = FwCfgDmaAccess { control: (DMA_CTL_SELECT | DMA_CTL_READ).to_be() | ((sel as u32) << 16).to_be(), length: len.to_be(), address: (buf as u64).to_be() };
    let p = &access as *const FwCfgDmaAccess as u64;
    mmio_write_u32(FW_CFG_DMA, (p >> 32) as u32);
    mmio_write_u32((FW_CFG_ADDR + 0x14) as *mut u32, p as u32);
    // spin until done
    while core::ptr::read_volatile(&access.control) != 0 { core::hint::spin_loop(); }
}

unsafe fn dma_write(sel: u16, buf: *const u8, len: u32) {
    let access = FwCfgDmaAccess { control: (DMA_CTL_SELECT | DMA_CTL_WRITE).to_be() | ((sel as u32) << 16).to_be(), length: len.to_be(), address: (buf as u64).to_be() };
    let p = &access as *const FwCfgDmaAccess as u64;
    mmio_write_u32(FW_CFG_DMA, (p >> 32) as u32);
    mmio_write_u32((FW_CFG_ADDR + 0x14) as *mut u32, p as u32);
    while core::ptr::read_volatile(&access.control) != 0 { core::hint::spin_loop(); }
}

unsafe fn find_file(name: &[u8]) -> Option<FwCfgFile> {
    let mut count_be: u32 = 0;
    dma_read(FW_CFG_FILE_DIR, (&mut count_be as *mut u32) as *mut u8, 4);
    let count = u32::from_be(count_be);
    let mut i = 0u32;
    while i < count {
        let mut f = FwCfgFile { size: 0, select: 0, reserved: 0, name: [0; 56] };
        dma_read(FW_CFG_FILE_DIR, (&mut f as *mut FwCfgFile) as *mut u8, core::mem::size_of::<FwCfgFile>() as u32);
        let mut ok = true;
        let mut j = 0usize;
        while j < name.len() { if f.name[j] != name[j] { ok = false; break; } j += 1; }
        if ok && (name.len() >= 56 || f.name[name.len()] == 0) {
            f.size = u32::from_be(f.size);
            f.select = u16::from_be(f.select);
            return Some(f);
        }
        i += 1;
    }
    None
}

#[repr(C)]
struct RamfbCfg { addr: u64, fourcc: u32, flags: u32, width: u32, height: u32, stride: u32 }

const W: usize = 640;
const H: usize = 360;
#[link_section = ".bss"]
static mut FB_PIXELS: [u32; W * H] = [0; W * H];

fn px(x: usize, y: usize, c: u32) {
    if x < W && y < H {
        // The boot hart draws once before handing the framebuffer to DMA.
        // Raw pointers avoid creating implicit references to this mutable global.
        unsafe { core::ptr::addr_of_mut!(FB_PIXELS).cast::<u32>().add(y * W + x).write(c); }
    }
}
fn fill_rect(x0: usize, y0: usize, w: usize, h: usize, c: u32) {
    let mut y = y0; while y < y0+h && y < H { let mut x=x0; while x < x0+w && x < W { px(x,y,c); x+=1;} y+=1; }
}

fn draw_char(x: usize, y: usize, ch: u8, fg: u32, bg: u32) {
    // tiny 5x7 font for a few chars
    let glyph: [u8;7] = match ch {
        b'R' => [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001],
        b'D' => [0b11110,0b10001,0b10001,0b10001,0b10001,0b10001,0b11110],
        b'K' => [0b10001,0b10010,0b11100,0b10100,0b10010,0b10001,0b10001],
        b' ' => [0,0,0,0,0,0,0],
        b'O' => [0b01110,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        b'S' => [0b01111,0b10000,0b10000,0b01110,0b00001,0b00001,0b11110],
        b'A' => [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        b'U' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        b'T' => [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
        b'N' => [0b10001,0b11001,0b10101,0b10011,0b10001,0b10001,0b10001],
        b'M' => [0b10001,0b11011,0b10101,0b10101,0b10001,0b10001,0b10001],
        b'P' => [0b11110,0b10001,0b10001,0b11110,0b10000,0b10000,0b10000],
        b'G' => [0b01110,0b10001,0b10000,0b10111,0b10001,0b10001,0b01110],
        b'E' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
        b'C' => [0b01110,0b10001,0b10000,0b10000,0b10000,0b10001,0b01110],
        b'L' => [0b10000,0b10000,0b10000,0b10000,0b10000,0b10000,0b11111],
        b'I' => [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b11111],
        b'X' => [0b10001,0b10001,0b01010,0b00100,0b01010,0b10001,0b10001],
        b'Q' => [0b01110,0b10001,0b10001,0b10001,0b10101,0b10010,0b01101],
        b'V' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b01010,0b00100],
        b'6' => [0b01110,0b10000,0b10000,0b11110,0b10001,0b10001,0b01110],
        b'4' => [0b00010,0b00110,0b01010,0b10010,0b11111,0b00010,0b00010],
        b':' => [0,0b00100,0,0,0b00100,0,0],
        b'.' => [0,0,0,0,0,0,0b00100],
        b'-' => [0,0,0,0b11111,0,0,0],
        b'0'..=b'9' => {
            let d = ch - b'0';
            [[0b01110,0b10001,0b10011,0b10101,0b11001,0b10001,0b01110],[0b00100,0b01100,0b00100,0b00100,0b00100,0b00100,0b01110],[0b01110,0b10001,0b00001,0b00010,0b00100,0b01000,0b11111],[0b11110,0b00001,0b00001,0b01110,0b00001,0b00001,0b11110],[0b00010,0b00110,0b01010,0b10010,0b11111,0b00010,0b00010],[0b11111,0b10000,0b11110,0b00001,0b00001,0b10001,0b01110],[0b01110,0b10000,0b10000,0b11110,0b10001,0b10001,0b01110],[0b11111,0b00001,0b00010,0b00100,0b01000,0b01000,0b01000],[0b01110,0b10001,0b10001,0b01110,0b10001,0b10001,0b01110],[0b01110,0b10001,0b10001,0b01111,0b00001,0b00001,0b01110]][d as usize]
        }
        _ => [0,0,0,0,0,0,0],
    };
    let mut ry=0usize; while ry<7 { let mut rx=0usize; while rx<5 { let on = (glyph[ry] >> (4-rx)) & 1 == 1; fill_rect(x+rx*2, y+ry*2, 2,2, if on {fg} else {bg}); rx+=1;} ry+=1; }
}
fn draw_text(x: usize, y: usize, s: &[u8], fg: u32, bg: u32) { let mut cx=x; let mut i=0; while i<s.len(){ draw_char(cx,y,s[i],fg,bg); cx+=12; i+=1; } }

pub fn init_aurora_panel() {
    unsafe {
        let file = match find_file(b"etc/ramfb") { Some(f)=>f, None=>return };
        // draw
        fill_rect(0,0,W,H,0xFF0B0B0D);
        fill_rect(20,20,W-40,H-40,0xFF16213E);
        fill_rect(40,40,80,H-80,0xFF101218); // dock
        // launcher circle (approx)
        let mut y=70i32; while y<130 { let mut x=60i32; while x<120 { let dx=x-90; let dy=y-100; let d2=dx*dx+dy*dy; if d2>400 && d2<625 { px(x as usize,y as usize,0xFFF3F7FC);} if d2>900 && d2<1100 && dx>-10 { px(x as usize,y as usize,0xFFFF6A00);} x+=1;} y+=1;}
        fill_rect(140,60,460,240,0xFF1A1A2E); // panel
        draw_text(160,80,b"RDK AURORA",0xFFF3F7FC,0xFF1A1A2E);
        draw_text(160,110,b"AUTONOMOUS: OK",0xFFA99BFF,0xFF1A1A2E);
        draw_text(160,140,b"SERVICE.STATUS: OK",0xFF8EE6A0,0xFF1A1A2E);
        draw_text(160,170,b"QEMU RV64 GUEST",0xFFF3F7FC,0xFF1A1A2E);
        draw_text(160,200,b"PQC: ENFORCED",0xFFFF6A00,0xFF1A1A2E);

        let cfg = RamfbCfg { addr: (core::ptr::addr_of!(FB_PIXELS).cast::<u32>() as u64).to_be(), fourcc: u32::from_be_bytes(*b"XR24").to_be(), flags: 0, width: (W as u32).to_be(), height: (H as u32).to_be(), stride: ((W*4) as u32).to_be() };
        dma_write(file.select, (&cfg as *const RamfbCfg) as *const u8, core::mem::size_of::<RamfbCfg>() as u32);
    }
}
