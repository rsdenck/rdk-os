//! RDK bare-metal device drivers for the RV64 QEMU virt platform.

mod pci;
pub(crate) mod virtio_block;
mod usb;
pub(crate) mod virtio_net;

pub fn probe() {
    virtio_block::probe();
    let mut window = pci::MmioWindow::new();
    for function in pci::root_functions() {
        usb::probe(function, &mut window);
    }
}
