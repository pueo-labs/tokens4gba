set -eu
mkdir -p target
arm-none-eabi-as --fatal-warnings -o target/ferry.o asm/ferry.s
arm-none-eabi-ld -Ttext=0x08000000 -o target/ferry.elf target/ferry.o
arm-none-eabi-objcopy -O binary target/ferry.elf target/ferry.gba
wc -c target/ferry.gba
sha256sum target/ferry.gba

arm-none-eabi-as --fatal-warnings -o target/vignette.o asm/vignette.s
arm-none-eabi-ld -Ttext=0x08000000 -o target/vignette.elf target/vignette.o
arm-none-eabi-objcopy -O binary target/vignette.elf target/vignette.gba
wc -c target/vignette.gba
sha256sum target/vignette.gba

arm-none-eabi-as --fatal-warnings -o target/survey.o asm/survey.s
arm-none-eabi-ld -Ttext=0x08000000 -o target/survey.elf target/survey.o
arm-none-eabi-objcopy -O binary target/survey.elf target/survey.gba
wc -c target/survey.gba
sha256sum target/survey.gba

arm-none-eabi-as --fatal-warnings -o target/lowwater.o asm/lowwater.s
arm-none-eabi-ld -Ttext=0x08000000 -o target/lowwater.elf target/lowwater.o
arm-none-eabi-objcopy -O binary target/lowwater.elf target/lowwater.gba
wc -c target/lowwater.gba
sha256sum target/lowwater.gba

# The game itself: target/nightferry.gba
cargo run --frozen --quiet -- build
