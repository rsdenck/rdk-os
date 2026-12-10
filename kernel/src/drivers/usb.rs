//! rdk-usb: xHCI controller discovery and capability-register probe.

use super::pci::{Function, MmioWindow};
use crate::uart::{uart_write_hex, uart_write_line, uart_write_str};

const XHCI_CLASS: u32 = 0x0c_03_30;

pub fn probe(function: Function, window: &mut MmioWindow) {
    if function.class() != XHCI_CLASS {
        return;
    }
    let Some(bar) = function.map_bar0(window) else {
        uart_write_line("RDK:USB:XHCI:BAR_UNAVAILABLE");
        return;
    };

    let cap = bar.read32(0).unwrap_or(0);
    let params = bar.read32(4).unwrap_or(0);
    let cap_length = (cap & 0xff) as usize;
    let version = cap >> 16;
    let ports = params >> 24;
    if !(0x0100..=0x01ff).contains(&version) || cap_length < 0x20 || ports == 0 {
        uart_write_line("RDK:USB:XHCI:CAP_UNAVAILABLE");
        return;
    }

    uart_write_str("RDK:USB:XHCI:VERSION=");
    uart_write_hex(version as usize);
    uart_write_str(" PORTS=");
    uart_write_hex(ports as usize);
    uart_write_line("");
    uart_write_line("RDK:USB:XHCI:OK");
}
