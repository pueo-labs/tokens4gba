use ferry::rom::{
    EWRAM_BYTES, HEADER_SIZE, HeaderState, IWRAM_BYTES, LogoState, MODE3_VRAM_BYTES, MemoryBudget,
    ROM_BASE, VRAM_BYTES, header_complement, inspect_rom, report_reader,
};
use std::{fs, io, process::Command};

fn arm_branch_to(target_offset: usize) -> [u8; 4] {
    let imm24 = (((target_offset as i32) - 8) / 4) as u32 & 0x00ff_ffff;
    (0xea00_0000u32 | imm24).to_le_bytes()
}

fn blank_dev_rom(size: usize, entry_offset: usize) -> Vec<u8> {
    let mut rom = vec![0u8; size];
    rom[0..4].copy_from_slice(&arm_branch_to(entry_offset));
    rom
}

fn formatted_header_rom(size: usize, entry_offset: usize) -> Vec<u8> {
    let mut rom = blank_dev_rom(size, entry_offset);
    rom[0x04] = 0x24; // non-zero placeholder logo byte (unchecked)
    rom[0xa0..0xac].copy_from_slice(b"NIGHT FERRY ");
    rom[0xac..0xb0].copy_from_slice(b"NFDE");
    rom[0xb0..0xb2].copy_from_slice(b"00");
    rom[0xb2] = 0x96;
    rom[0xbd] = header_complement(&rom[0xa0..=0xbc]);
    rom
}

#[test]
fn accepts_blank_dev_and_gbatek_headers_with_exact_entry_and_budgets() {
    let dev = blank_dev_rom(1108, 0x11c);
    let layout = inspect_rom(&dev).unwrap();
    assert_eq!(layout.size, 1108);
    assert_eq!(layout.payload_bytes, 1108 - HEADER_SIZE);
    assert_eq!(layout.entry_offset, 0x11c);
    assert_eq!(layout.entry_address, ROM_BASE + 0x11c);
    assert_eq!(layout.logo, LogoState::Blank);
    assert_eq!(layout.header, HeaderState::BlankDevHeader);

    let full = formatted_header_rom(4096, 0xc0);
    let layout2 = inspect_rom(&full).unwrap();
    assert_eq!(layout2.entry_address, ROM_BASE + 0xc0);
    assert_eq!(layout2.logo, LogoState::PresentUnchecked);
    assert_eq!(layout2.header, HeaderState::CheckedComplement);

    let budget = MemoryBudget {
        iwram: 0,
        ewram: 0,
        vram: MODE3_VRAM_BYTES,
    };
    let rem = budget.remaining().unwrap();
    assert_eq!(rem.iwram, IWRAM_BYTES);
    assert_eq!(rem.ewram, EWRAM_BYTES);
    assert_eq!(rem.vram, VRAM_BYTES - MODE3_VRAM_BYTES);
}

#[test]
fn rejects_malformed_headers_corrupt_checksums_and_overbudget_ram() {
    // Truncated or unaligned ROM.
    assert!(inspect_rom(&blank_dev_rom(HEADER_SIZE - 4, 0xc0)).is_err());
    let mut unaligned = blank_dev_rom(256, 0xc0);
    unaligned.push(0);
    assert_eq!(
        inspect_rom(&unaligned),
        Err("ROM size is not 4-byte ARM word aligned")
    );

    // Non-branch entry instruction.
    let mut bad_entry = blank_dev_rom(256, 0xc0);
    bad_entry[0..4].copy_from_slice(&0xe3a0_0000u32.to_le_bytes());
    assert_eq!(
        inspect_rom(&bad_entry),
        Err("entry instruction at 0x00 is not an unconditional ARM branch")
    );

    // Entry landing inside header or past EOF.
    assert!(inspect_rom(&blank_dev_rom(256, 0x40)).is_err());
    assert!(inspect_rom(&blank_dev_rom(256, 0x200)).is_err());

    // Missing fixed 0x96 byte or bad complement checksum.
    let mut bad_fixed = formatted_header_rom(512, 0xc0);
    bad_fixed[0xb2] = 0x00;
    assert_eq!(
        inspect_rom(&bad_fixed),
        Err("missing fixed 0x96 byte at 0xB2")
    );
    let mut bad_sum = formatted_header_rom(512, 0xc0);
    bad_sum[0xa0] ^= 1;
    assert_eq!(
        inspect_rom(&bad_sum),
        Err("header complement checksum mismatch")
    );

    // Oversized stream rejected cleanly.
    assert!(
        report_reader(io::repeat(0), MemoryBudget::default())
            .unwrap_err()
            .contains("32 MiB")
    );

    // Stock RAM limits enforced separately per pool.
    assert!(
        MemoryBudget {
            iwram: IWRAM_BYTES + 1,
            ewram: 0,
            vram: 0,
        }
        .remaining()
        .is_err()
    );
    assert!(
        MemoryBudget {
            iwram: 0,
            ewram: EWRAM_BYTES + 1,
            vram: 0,
        }
        .remaining()
        .is_err()
    );
    assert!(
        MemoryBudget {
            iwram: 0,
            ewram: 0,
            vram: VRAM_BYTES + 1,
        }
        .remaining()
        .is_err()
    );
}

#[test]
fn cli_inspect_reports_layout_and_rejects_bad_inputs() {
    let tmp = std::env::temp_dir().join(format!("gba-inspect-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir(&tmp).unwrap();
    let path = tmp.join("sample.gba");

    let dev = blank_dev_rom(1108, 0x11c);
    fs::write(&path, &dev).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ferry"))
        .args(["inspect"])
        .arg(&path)
        .args(["--vram", "76800"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("entry 0x0800011c") && text.contains("21504 free"));
    assert!(text.contains("stock GBA BIOS boot unsupported"));
    assert!(!text.contains("NIGHT FERRY"));

    // Over-budget VRAM fails nonzero.
    let over = Command::new(env!("CARGO_BIN_EXE_ferry"))
        .args(["inspect"])
        .arg(&path)
        .args(["--vram", "98305"])
        .output()
        .unwrap();
    assert!(!over.status.success());

    // Missing args fails nonzero.
    let bad = Command::new(env!("CARGO_BIN_EXE_ferry")).output().unwrap();
    assert!(!bad.status.success());

    fs::remove_file(&path).unwrap();
    fs::remove_dir(&tmp).unwrap();
}
