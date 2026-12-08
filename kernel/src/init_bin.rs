//! init_bin.rs — Código binário do processo init (modo usuário, M4).
//! Gerado a partir de kernel/src/init.S (montado manualmente como blob PC-relativo).
//! Faz: write("RDK:INIT:modo usuario OK\r\n") ; exit()

pub const INIT_CODE: &[u8] = &[
    // auipc a0, 0
    0x17, 0x05, 0x00, 0x00,
    // addi  a0, a0, 28   (a0 -> msg)
    0x13, 0x05, 0xC5, 0x01,
    // addi  a1, x0, 27   (len)
    0x93, 0x05, 0xB0, 0x01,
    // addi  a7, x0, 1    (SYSCALL_WRITE)
    0x93, 0x08, 0x10, 0x00,
    // ecall
    0x73, 0x00, 0x00, 0x00,
    // addi  a7, x0, 2    (SYSCALL_EXIT)
    0x93, 0x08, 0x20, 0x00,
    // ecall
    0x73, 0x00, 0x00, 0x00,
    // msg: "RDK:INIT:modo usuario OK\r\n" (27 bytes)
    b'R', b'D', b'K', b':', b'I', b'N', b'I', b'T', b':',
    b'm', b'o', b'd', b'o', b' ',
    b'u', b's', b'u', b'a', b'r', b'i', b'o', b' ',
    b'O', b'K', b'\r', b'\n',
];

pub const INIT_CODE_LEN: usize = INIT_CODE.len();
