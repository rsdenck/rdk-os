//! Single-hart validation firmware, never enters U-mode or runs an untrusted image.
#![no_std]
#![no_main]

#[path = "../../kernel/src/elf.rs"]
mod elf;
use core::{
    arch::{asm, global_asm},
    ptr, slice,
};
use elf::PAGE;

global_asm!(include_str!("probe.S"));
extern "C" {
    fn check_denials(code: usize, ro: usize, rw: usize);
}

fn line(bytes: &[u8]) {
    for &b in bytes.iter().chain(b"\n") {
        unsafe {
            while ptr::read_volatile(0x10000005 as *const u8) & 32 == 0 {}
            ptr::write_volatile(0x10000000 as *mut u8, b);
        }
    }
}

fn stop(value: u32) -> ! {
    unsafe {
        ptr::write_volatile(0x100000 as *mut u32, value);
    }
    loop {
        core::hint::spin_loop()
    }
}

#[no_mangle]
extern "C" fn fail() -> ! {
    line(b"RDK:ELF:FAIL");
    stop(0x13333)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    fail()
}

// The generic QEMU loader places a length-prefixed file outside the destination.
// M-mode ignores unlocked entries. Lock the three entries until VM reset.
#[no_mangle]
unsafe extern "C" fn load_and_test() -> ! {
    let input = 0x82000000 as *const usize;
    let len = input.read_volatile();
    assert!(len <= 16 * 1024 * 1024);
    let bytes = slice::from_raw_parts(input.add(1).cast(), len);
    let Some(segments) = elf::parse(bytes, 0x80000000, 0x80400000) else {
        line(b"RDK:ELF:REJECT");
        stop(0x5555);
    };
    let [rx, ro, rw] = segments;
    assert!(rw.end > rw.start + rw.file.len());
    // Pre-fill the BSS so zero-filled QEMU RAM cannot mask a missing clear.
    for addr in rw.start + rw.file.len()..rw.end {
        (addr as *mut u8).write_volatile(0xa5);
    }
    for seg in segments {
        let dst = seg.start as *mut u8;
        let size = seg.end.next_multiple_of(PAGE) - seg.start;
        ptr::write_bytes(dst, 0, size);
        ptr::copy_nonoverlapping(seg.file.as_ptr(), dst, seg.file.len());
    }
    let locked_tor = |s: elf::Segment| 0x88 | s.rights;
    let cfg = locked_tor(rx) << 8 | locked_tor(ro) << 16 | locked_tor(rw) << 24;
    let actual: usize;
    asm!(
        "fence.i",
        "csrw pmpaddr0, {base}",
        "csrw pmpaddr1, {ro}",
        "csrw pmpaddr2, {rw}",
        "csrw pmpaddr3, {end}",
        "csrw pmpcfg0, {cfg}",
        "csrr {actual}, pmpcfg0",
        base=in(reg) rx.start>>2, ro=in(reg) ro.start>>2, rw=in(reg) rw.start>>2,
        end=in(reg) rw.end.next_multiple_of(PAGE)>>2,
        cfg=in(reg) cfg, actual=out(reg) actual,
    );
    assert_eq!(actual, cfg);
    for seg in segments {
        for (i, &b) in seg.file.iter().enumerate() {
            assert_eq!(((seg.start + i) as *const u8).read_volatile(), b);
        }
        for i in seg.start + seg.file.len()..seg.end {
            assert_eq!((i as *const u8).read_volatile(), 0);
        }
    }
    line(b"RDK:ELF:LOAD:READ:BSS:OK");
    // Execute only an aligned c.jr ra (ret) already present in the RX segment.
    let ret = rx
        .file
        .chunks_exact(2)
        .position(|b| b == [0x82, 0x80])
        .unwrap();
    asm!("jalr ra, 0({})", in(reg) rx.start+ret*2, out("ra") _);
    for addr in [rw.start, rw.end - 1] {
        let p = addr as *mut u8;
        let saved = p.read_volatile();
        p.write_volatile(!saved);
        assert_eq!(p.read_volatile(), !saved);
        p.write_volatile(saved);
    }
    line(b"RDK:ELF:RX:EXEC:RW:WRITE:OK");
    check_denials(rx.start, ro.start, rw.start);
    line(b"RDK:ELF:RX:RO:STORE_FAULT:RO:RW:FETCH_FAULT:OK");
    stop(0x5555)
}
