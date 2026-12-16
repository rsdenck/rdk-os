//! Bounded FDT reader for the single-hart QEMU virt interrupt profile.

const MAGIC: u32 = 0xd00d_feed;
const MAX_FDT_SIZE: usize = 1024 * 1024;
const RAM_START: usize = 0x8000_0000;
const MAX_DEPTH: usize = 24;
const MAX_DEVICES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VirtioIrq {
    pub base: usize,
    pub source: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IrqProfile {
    pub plic_base: usize,
    pub plic_size: usize,
    pub max_source: u32,
    pub virtio: [Option<VirtioIrq>; MAX_DEVICES],
    pub virtio_count: usize,
}

#[derive(Clone, Copy)]
struct Node {
    address_cells: usize,
    size_cells: usize,
    parent_address_cells: usize,
    parent_size_cells: usize,
    phandle: u32,
    interrupt_cells: usize,
    interrupt_parent: u32,
    interrupt: u32,
    source_count: u32,
    machine_context_zero: bool,
    context_cpu_phandle: u32,
    is_cpu: bool,
    is_cpu_intc: bool,
    reg_base: usize,
    reg_size: usize,
    is_plic: bool,
    is_virtio: bool,
}

impl Node {
    const EMPTY: Self = Self {
        address_cells: 2,
        size_cells: 1,
        parent_address_cells: 2,
        parent_size_cells: 1,
        phandle: 0,
        interrupt_cells: 0,
        interrupt_parent: 0,
        interrupt: u32::MAX,
        source_count: 0,
        machine_context_zero: false,
        context_cpu_phandle: 0,
        is_cpu: false,
        is_cpu_intc: false,
        reg_base: 0,
        reg_size: 0,
        is_plic: false,
        is_virtio: false,
    };
}

fn be32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn be64_cells(data: &[u8]) -> Option<usize> {
    let mut value = 0usize;
    for byte in data {
        value = value.checked_mul(256)?.checked_add(*byte as usize)?;
    }
    Some(value)
}

fn strings_contain(data: &[u8], expected: &[u8]) -> bool {
    data.split(|byte| *byte == 0).any(|item| item == expected)
}

fn property_string<'a>(strings: &'a [u8], offset: usize) -> Option<&'a [u8]> {
    let tail = strings.get(offset..)?;
    let end = tail.iter().position(|byte| *byte == 0)?;
    Some(&tail[..end])
}

pub fn parse(data: &[u8]) -> Option<IrqProfile> {
    if data.len() < 40 || be32(data, 0)? != MAGIC {
        return None;
    }
    let total = be32(data, 4)? as usize;
    let struct_offset = be32(data, 8)? as usize;
    let strings_offset = be32(data, 12)? as usize;
    let strings_size = be32(data, 32)? as usize;
    let struct_size = be32(data, 36)? as usize;
    if total > data.len() || total > MAX_FDT_SIZE || total < 40 {
        return None;
    }
    let struct_end = struct_offset.checked_add(struct_size)?;
    let strings_end = strings_offset.checked_add(strings_size)?;
    if struct_offset < 40 || struct_end > total || strings_end > total {
        return None;
    }
    let structure = &data[struct_offset..struct_end];
    let strings = &data[strings_offset..strings_end];
    let mut nodes = [Node::EMPTY; MAX_DEPTH];
    let mut depth = 0usize;
    let mut cursor = 0usize;
    let mut plic: Option<(u32, usize, usize, u32, u32)> = None;
    let mut hart0_intc_phandle = 0u32;
    let mut virtio_nodes = [None; MAX_DEVICES];
    let mut virtio_count = 0usize;
    let mut ended = false;

    while cursor + 4 <= structure.len() {
        let token = be32(structure, cursor)?;
        cursor += 4;
        match token {
            1 => {
                if depth >= MAX_DEPTH {
                    return None;
                }
                let end = structure
                    .get(cursor..)?
                    .iter()
                    .position(|byte| *byte == 0)?
                    + cursor;
                cursor = (end + 4) & !3;
                let mut node = Node::EMPTY;
                if depth > 0 {
                    let parent = nodes[depth - 1];
                    node.parent_address_cells = parent.address_cells;
                    node.parent_size_cells = parent.size_cells;
                    node.interrupt_parent = parent.interrupt_parent;
                }
                nodes[depth] = node;
                depth += 1;
            }
            2 => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                let node = nodes[depth];
                if node.is_cpu_intc && node.phandle != 0 && depth > 0 {
                    let parent = nodes[depth - 1];
                    if parent.is_cpu && parent.reg_base == 0 {
                        hart0_intc_phandle = node.phandle;
                    }
                }
                if node.is_plic
                    && node.phandle != 0
                    && node.reg_base != 0
                    && node.reg_size != 0
                    && node.interrupt_cells == 1
                    && node.machine_context_zero
                    && node.source_count > 0
                    && node.source_count <= 96
                {
                    plic = Some((
                        node.phandle,
                        node.reg_base,
                        node.reg_size,
                        node.source_count + 1,
                        node.context_cpu_phandle,
                    ));
                }
                if node.is_virtio && node.reg_base != 0 && node.interrupt != u32::MAX {
                    if virtio_count >= MAX_DEVICES {
                        return None;
                    }
                    virtio_nodes[virtio_count] =
                        Some((node.reg_base, node.interrupt, node.interrupt_parent));
                    virtio_count += 1;
                }
            }
            3 => {
                if depth == 0 {
                    return None;
                }
                let length = be32(structure, cursor)? as usize;
                let name_offset = be32(structure, cursor + 4)? as usize;
                cursor += 8;
                let value_end = cursor.checked_add(length)?;
                let value = structure.get(cursor..value_end)?;
                let name = property_string(strings, name_offset)?;
                let node = &mut nodes[depth - 1];
                match name {
                    b"#address-cells" if length == 4 => {
                        node.address_cells = be32(value, 0)? as usize
                    }
                    b"#size-cells" if length == 4 => node.size_cells = be32(value, 0)? as usize,
                    b"#interrupt-cells" if length == 4 => {
                        node.interrupt_cells = be32(value, 0)? as usize
                    }
                    b"phandle" | b"linux,phandle" if length == 4 => node.phandle = be32(value, 0)?,
                    b"riscv,ndev" if length == 4 => node.source_count = be32(value, 0)?,
                    b"interrupts-extended" if length >= 8 => {
                        node.machine_context_zero = be32(value, 4)? == 11;
                        node.context_cpu_phandle = be32(value, 0)?;
                    }
                    b"interrupt-parent" if length == 4 => node.interrupt_parent = be32(value, 0)?,
                    b"interrupts" if length >= 4 => node.interrupt = be32(value, 0)?,
                    b"reg" => {
                        let cells = node
                            .parent_address_cells
                            .checked_add(node.parent_size_cells)?;
                        let bytes = cells.checked_mul(4)?;
                        if cells == 0
                            || length < bytes
                            || node.parent_address_cells > 2
                            || node.parent_size_cells > 2
                        {
                            return None;
                        }
                        let address_bytes = node.parent_address_cells * 4;
                        node.reg_base = be64_cells(&value[..address_bytes])?;
                        node.reg_size = be64_cells(&value[address_bytes..bytes])?;
                    }
                    b"compatible" => {
                        node.is_plic = strings_contain(value, b"riscv,plic0")
                            || strings_contain(value, b"sifive,plic-1.0.0");
                        node.is_virtio = strings_contain(value, b"virtio,mmio");
                        node.is_cpu_intc = strings_contain(value, b"riscv,cpu-intc");
                    }
                    b"device_type" => node.is_cpu = strings_contain(value, b"cpu"),
                    _ => {}
                }
                cursor = (value_end + 3) & !3;
            }
            4 => {}
            9 => {
                ended = true;
                break;
            }
            _ => return None,
        }
    }
    if !ended || depth != 0 {
        return None;
    }
    let (plic_phandle, plic_base, plic_size, max_source, context_cpu_phandle) = plic?;
    if hart0_intc_phandle == 0 || context_cpu_phandle != hart0_intc_phandle {
        return None;
    }
    if plic_base.checked_add(plic_size).is_none() {
        return None;
    }
    let mut profile = IrqProfile {
        plic_base,
        plic_size,
        max_source,
        virtio: [None; MAX_DEVICES],
        virtio_count: 0,
    };
    for item in virtio_nodes.into_iter().flatten() {
        let (base, source, parent) = item;
        if parent != plic_phandle || source == 0 || source >= max_source || base % 0x1000 != 0 {
            continue;
        }
        if profile.virtio[..profile.virtio_count]
            .iter()
            .flatten()
            .any(|device| device.base == base || device.source == source)
        {
            return None;
        }
        profile.virtio[profile.virtio_count] = Some(VirtioIrq { base, source });
        profile.virtio_count += 1;
    }
    Some(profile)
}

/// Read the bootloader-provided DTB after checking pointer alignment and header bounds.
pub unsafe fn profile_from_address(address: usize) -> Option<IrqProfile> {
    if address < RAM_START || address.checked_add(40).is_none() || address & 7 != 0 {
        return None;
    }
    let header = core::slice::from_raw_parts(address as *const u8, 40);
    if be32(header, 0)? != MAGIC {
        return None;
    }
    let total = be32(header, 4)? as usize;
    if !(40..=MAX_FDT_SIZE).contains(&total) || address.checked_add(total).is_none() {
        return None;
    }
    parse(core::slice::from_raw_parts(address as *const u8, total))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_u32(output: &mut std::vec::Vec<u8>, value: u32) {
        output.extend_from_slice(&value.to_be_bytes());
    }

    fn push_property(
        structure: &mut std::vec::Vec<u8>,
        strings: &mut std::vec::Vec<u8>,
        name: &[u8],
        value: &[u8],
    ) {
        let name_offset = strings.len() as u32;
        strings.extend_from_slice(name);
        strings.push(0);
        push_u32(structure, 3);
        push_u32(structure, value.len() as u32);
        push_u32(structure, name_offset);
        structure.extend_from_slice(value);
        while structure.len() % 4 != 0 {
            structure.push(0);
        }
    }

    fn cells(values: &[u32]) -> std::vec::Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect()
    }

    fn valid_tree() -> std::vec::Vec<u8> {
        let mut structure = std::vec::Vec::new();
        let mut strings = std::vec::Vec::new();
        push_u32(&mut structure, 1);
        structure.extend_from_slice(&[0, 0, 0, 0]);
        push_property(
            &mut structure,
            &mut strings,
            b"#address-cells",
            &2u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"#size-cells",
            &2u32.to_be_bytes(),
        );
        push_u32(&mut structure, 1);
        structure.extend_from_slice(b"cpus\0");
        while structure.len() % 4 != 0 {
            structure.push(0);
        }
        push_property(
            &mut structure,
            &mut strings,
            b"#address-cells",
            &1u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"#size-cells",
            &0u32.to_be_bytes(),
        );
        push_u32(&mut structure, 1);
        structure.extend_from_slice(b"cpu@0\0");
        while structure.len() % 4 != 0 {
            structure.push(0);
        }
        push_property(&mut structure, &mut strings, b"device_type", b"cpu\0");
        push_property(&mut structure, &mut strings, b"reg", &0u32.to_be_bytes());
        push_u32(&mut structure, 1);
        structure.extend_from_slice(b"interrupt-controller\0");
        while structure.len() % 4 != 0 {
            structure.push(0);
        }
        push_property(
            &mut structure,
            &mut strings,
            b"compatible",
            b"riscv,cpu-intc\0",
        );
        push_property(
            &mut structure,
            &mut strings,
            b"phandle",
            &2u32.to_be_bytes(),
        );
        push_u32(&mut structure, 2);
        push_u32(&mut structure, 2);
        push_u32(&mut structure, 2);
        push_u32(&mut structure, 1);
        structure.extend_from_slice(b"plic@c000000\0");
        while structure.len() % 4 != 0 {
            structure.push(0);
        }
        push_property(
            &mut structure,
            &mut strings,
            b"compatible",
            b"sifive,plic-1.0.0\0riscv,plic0\0",
        );
        push_property(
            &mut structure,
            &mut strings,
            b"phandle",
            &3u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"#interrupt-cells",
            &1u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"riscv,ndev",
            &96u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"interrupts-extended",
            &cells(&[2, 11, 2, 9]),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"reg",
            &cells(&[0, 0x0c00_0000, 0, 0x0060_0000]),
        );
        push_u32(&mut structure, 2);
        push_u32(&mut structure, 1);
        structure.extend_from_slice(b"virtio_mmio@10001000\0");
        while structure.len() % 4 != 0 {
            structure.push(0);
        }
        push_property(
            &mut structure,
            &mut strings,
            b"compatible",
            b"virtio,mmio\0",
        );
        push_property(
            &mut structure,
            &mut strings,
            b"interrupt-parent",
            &3u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"interrupts",
            &5u32.to_be_bytes(),
        );
        push_property(
            &mut structure,
            &mut strings,
            b"reg",
            &cells(&[0, 0x1000_1000, 0, 0x1000]),
        );
        push_u32(&mut structure, 2);
        push_u32(&mut structure, 2);
        push_u32(&mut structure, 9);

        let struct_offset = 40usize;
        let strings_offset = struct_offset + structure.len();
        let total = strings_offset + strings.len();
        let mut blob = std::vec![0u8; 40];
        blob[0..4].copy_from_slice(&MAGIC.to_be_bytes());
        blob[4..8].copy_from_slice(&(total as u32).to_be_bytes());
        blob[8..12].copy_from_slice(&(struct_offset as u32).to_be_bytes());
        blob[12..16].copy_from_slice(&(strings_offset as u32).to_be_bytes());
        blob[20..24].copy_from_slice(&17u32.to_be_bytes());
        blob[24..28].copy_from_slice(&16u32.to_be_bytes());
        blob[32..36].copy_from_slice(&(strings.len() as u32).to_be_bytes());
        blob[36..40].copy_from_slice(&(structure.len() as u32).to_be_bytes());
        blob.extend_from_slice(&structure);
        blob.extend_from_slice(&strings);
        blob
    }

    #[test]
    fn rejects_bad_magic_and_truncated_header() {
        assert_eq!(parse(&[0; 39]), None);
        assert_eq!(parse(&[0; 40]), None);
    }

    #[test]
    fn rejects_overflowing_and_out_of_bounds_blocks() {
        let mut header = [0u8; 40];
        header[0..4].copy_from_slice(&MAGIC.to_be_bytes());
        header[4..8].copy_from_slice(&40u32.to_be_bytes());
        header[8..12].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(parse(&header), None);
    }

    #[test]
    fn discovers_plic_and_virtio_irq_from_tree() {
        let profile = parse(&valid_tree()).expect("valid FDT profile");
        assert_eq!(profile.plic_base, 0x0c00_0000);
        assert_eq!(profile.plic_size, 0x0060_0000);
        assert_eq!(profile.max_source, 97);
        assert_eq!(profile.virtio_count, 1);
        assert_eq!(
            profile.virtio[0],
            Some(VirtioIrq {
                base: 0x1000_1000,
                source: 5
            })
        );
    }

    #[test]
    fn rejects_header_size_smaller_than_tree() {
        let mut blob = valid_tree();
        let profile = parse(&blob).unwrap();
        assert_eq!(profile.virtio_count, 1);
        blob[4..8].copy_from_slice(&39u32.to_be_bytes());
        assert_eq!(parse(&blob), None);
    }
}
