//! RDK bare-metal device drivers for the RV64 QEMU virt platform.

mod pci;
mod usb;
pub(crate) mod virtio_net;

pub fn probe() {
    let mut window = pci::MmioWindow::new();
    for function in pci::root_functions() {
        usb::probe(function, &mut window);
    }
}
