//! Read-only GBA ROM header and stock memory-budget inspector (GBATEK profile).
//!
//! No image-supplied title or code string is printed or executed. Passing does
//! not claim BIOS logo validity, VBlank timing, or physical hardware support.

use std::io::Read;

pub const ROM_BASE: u32 = 0x0800_0000;
pub const HEADER_SIZE: usize = 0xc0;
pub const MAX_ROM_SIZE: usize = 32 * 1024 * 1024;
pub const IWRAM_BYTES: u64 = 32 * 1024;
pub const EWRAM_BYTES: u64 = 256 * 1024;
pub const VRAM_BYTES: u64 = 96 * 1024;
pub const MODE3_VRAM_BYTES: u64 = 240 * 160 * 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogoState {
    Blank,
    PresentUnchecked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderState {
    BlankDevHeader,
    CheckedComplement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RomLayout {
    pub size: usize,
    pub payload_bytes: usize,
    pub entry_offset: usize,
    pub entry_address: u32,
    pub logo: LogoState,
    pub header: HeaderState,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoryBudget {
    pub iwram: u64,
    pub ewram: u64,
    pub vram: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryRemaining {
    pub iwram: u64,
    pub ewram: u64,
    pub vram: u64,
}

impl MemoryBudget {
    pub fn remaining(&self) -> Result<MemoryRemaining, &'static str> {
        let iwram = IWRAM_BYTES
            .checked_sub(self.iwram)
            .ok_or("IWRAM reserve exceeds 32 KiB stock limit")?;
        let ewram = EWRAM_BYTES
            .checked_sub(self.ewram)
            .ok_or("EWRAM reserve exceeds 256 KiB stock limit")?;
        let vram = VRAM_BYTES
            .checked_sub(self.vram)
            .ok_or("VRAM reserve exceeds 96 KiB stock limit")?;
        Ok(MemoryRemaining { iwram, ewram, vram })
    }
}

/// Compute the GBATEK header complement checksum over bytes `0xA0..=0xBC`.
pub fn header_complement(header_fields: &[u8]) -> u8 {
    let sum = header_fields
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    sum.wrapping_add(0x19).wrapping_neg()
}

/// Inspect a GBA ROM image in memory without executing or printing ROM strings.
pub fn inspect_rom(rom: &[u8]) -> Result<RomLayout, &'static str> {
    if rom.len() < HEADER_SIZE {
        return Err("truncated GBA header");
    }
    if rom.len() > MAX_ROM_SIZE {
        return Err("image exceeds 32 MiB stock GBA ROM window");
    }
    if !rom.len().is_multiple_of(4) {
        return Err("ROM size is not 4-byte ARM word aligned");
    }
    let entry_word = u32::from_le_bytes([rom[0], rom[1], rom[2], rom[3]]);
    if entry_word >> 24 != 0xea {
        return Err("entry instruction at 0x00 is not an unconditional ARM branch");
    }
    let imm24 = ((entry_word & 0x00ff_ffff) as i32) << 8 >> 8;
    let target = 8i64 + i64::from(imm24) * 4;
    if target < HEADER_SIZE as i64 || target >= rom.len() as i64 {
        return Err("entry branch target lies outside ROM payload");
    }
    let entry_offset = target as usize;
    let logo = if rom[0x04..0xa0].iter().all(|&b| b == 0) {
        LogoState::Blank
    } else {
        LogoState::PresentUnchecked
    };
    let header = if rom[0x04..HEADER_SIZE].iter().all(|&b| b == 0) {
        HeaderState::BlankDevHeader
    } else {
        if rom[0xb2] != 0x96 {
            return Err("missing fixed 0x96 byte at 0xB2");
        }
        let expected = header_complement(&rom[0xa0..=0xbc]);
        if rom[0xbd] != expected {
            return Err("header complement checksum mismatch");
        }
        HeaderState::CheckedComplement
    };
    Ok(RomLayout {
        size: rom.len(),
        payload_bytes: rom.len() - HEADER_SIZE,
        entry_offset,
        entry_address: ROM_BASE + entry_offset as u32,
        logo,
        header,
    })
}

/// Read up to 32 MiB + 1 byte from `reader` and format a static GBA layout report.
pub fn report_reader(mut reader: impl Read, budget: MemoryBudget) -> Result<String, String> {
    let mut rom = Vec::new();
    reader
        .by_ref()
        .take((MAX_ROM_SIZE + 1) as u64)
        .read_to_end(&mut rom)
        .map_err(|e| e.to_string())?;
    let layout = inspect_rom(&rom).map_err(str::to_owned)?;
    let rem = budget.remaining().map_err(str::to_owned)?;
    let logo_note = match layout.logo {
        LogoState::Blank => "blank logo field, stock GBA BIOS boot unsupported",
        LogoState::PresentUnchecked => "logo and BIOS compatibility unchecked",
    };
    let header_note = match layout.header {
        HeaderState::BlankDevHeader => "blank development header (skip BIOS only)",
        HeaderState::CheckedComplement => "fixed 0x96 and header complement checksum match",
    };
    Ok(format!(
        "GBA ROM | {} bytes ({} header + {} payload) | entry {:#010x} (offset {:#x})\n{}\n{}\nRAM reserves: IWRAM {}/{} ({} free) | EWRAM {}/{} ({} free) | VRAM {}/{} ({} free)",
        layout.size,
        HEADER_SIZE,
        layout.payload_bytes,
        layout.entry_address,
        layout.entry_offset,
        header_note,
        logo_note,
        budget.iwram,
        IWRAM_BYTES,
        rem.iwram,
        budget.ewram,
        EWRAM_BYTES,
        rem.ewram,
        budget.vram,
        VRAM_BYTES,
        rem.vram,
    ))
}
