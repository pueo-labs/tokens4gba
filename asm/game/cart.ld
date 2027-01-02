/* Night Ferry Dispatch: program and art in ROM, hot code copied to IWRAM. */
ENTRY(_start)
SECTIONS
{
  .rom 0x08000000 : { *(.header) *(.text) *(.rodata) . = ALIGN(4); __iwram_load = .; }
  .iwram 0x03000000 : AT(__iwram_load)
  {
    __iwram_start = .;
    *(.iwram)
    . = ALIGN(4);
    __iwram_code_end = .;
  }
  .ibss (NOLOAD) : { *(.ibss) . = ALIGN(4); __iwram_end = .; }
  .ewram 0x02000000 (NOLOAD) : { *(.state) *(.ewram) . = ALIGN(4); __ewram_end = .; }
  /DISCARD/ : { *(.ARM.attributes) *(.comment) }
}
/* The stacks sit at the top of IWRAM. Leave them 1 KiB clear of the BIOS area. */
ASSERT(__iwram_end <= 0x03007a00, "working data runs into the stacks")
ASSERT(__ewram_end <= 0x02040000, "external working RAM is full")
