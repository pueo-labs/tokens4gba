set -eu
mkdir -p target
arm-none-eabi-as --fatal-warnings -o target/ferry.o asm/ferry.s
arm-none-eabi-ld -Ttext=0x08000000 -o target/ferry.elf target/ferry.o
arm-none-eabi-objcopy -O binary target/ferry.elf target/ferry.gba
wc -c target/ferry.gba
sha256sum target/ferry.gba
