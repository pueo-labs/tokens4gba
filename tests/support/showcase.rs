use super::{Machine, image};
use std::{collections::BTreeMap, fmt::Write, path::Path};

fn rgb(pixel: u16) -> u32 {
    let channel = |shift: u32| {
        let value = u32::from(pixel) >> shift & 31;
        (value << 3) | (value >> 2)
    };
    channel(0) << 16 | channel(5) << 8 | channel(10)
}

// Encode each scanline as integer rectangles. All four views share this
// literal block. The screen is painted last, outside every glass layer.
fn display(pixels: &[u16]) -> String {
    assert_eq!(pixels.len(), 240 * 160);
    let mut paths = BTreeMap::<u32, String>::new();
    for (y, row) in pixels.as_chunks::<240>().0.iter().enumerate() {
        let mut x = 0;
        for run in row.chunk_by(|a, b| a == b) {
            let n = run.len();
            write!(paths.entry(rgb(run[0])).or_default(), "M{x} {y}h{n}v1H{x}Z").unwrap();
            x += n;
        }
    }
    let mut text = String::from("<g shape-rendering=\"crispEdges\">\n");
    for (color, path) in paths {
        writeln!(text, "<path fill=\"#{color:06x}\" d=\"{path}\"/>").unwrap();
    }
    text.push_str("</g>");
    text
}

fn surround(view: i32) -> String {
    let rear = 4 * view;
    let rim = -2 * view;
    let shine = 8 * view;
    format!(
        r##"<defs>
<linearGradient id="sea" x2="0" y2="1"><stop stop-color="#082035"/><stop offset="1" stop-color="#136276"/></linearGradient>
<linearGradient id="shell" x2="0" y2="1"><stop stop-color="#487687"/><stop offset=".08" stop-color="#315768"/><stop offset="1" stop-color="#17364a"/></linearGradient>
<linearGradient id="brass" x2="0" y2="1"><stop stop-color="#ffedaf"/><stop offset="1" stop-color="#ea9854"/></linearGradient>
<pattern id="slots" width="4" height="5" patternUnits="userSpaceOnUse"><rect width="2" height="3" rx="1" fill="#081e30"/></pattern>
<g id="dial"><circle r="10" fill="#0a1f31"/><circle cy="-1" r="8.5" fill="url(#brass)"/><circle cy="-1" r="6.5" fill="#b35b39"/><circle cy="-2" r="6" fill="#f79451"/></g>
</defs>
<rect width="384" height="220" fill="url(#sea)"/>
<g transform="translate({rear} 0)" fill="none" stroke="#8af2dc" stroke-opacity=".22">
<path d="M-5 20Q36 0 82 15T175 11T265 14T389 5 M-5 25Q36 5 82 20T175 16T265 19T389 10 M-5 215Q39 196 87 207T174 205T265 206T390 205 M-5 220Q39 201 87 212T174 210T265 211T390 210"/>
</g>
<g transform="translate({rim} 0)">
<rect x="12" y="12" width="360" height="201" rx="35" fill="#06182a"/>
<rect x="12" y="8" width="360" height="198" rx="35" fill="url(#shell)" stroke="#76acb4"/>
<rect x="17" y="13" width="350" height="188" rx="30" fill="none" stroke="#7099a2" stroke-opacity=".45"/>
<rect x="61" y="18" width="262" height="182" rx="10" fill="#0b1e30" stroke="#081825" stroke-width="2"/>
<rect x="65" y="22" width="254" height="174" rx="7" fill="#152c40" stroke="#527685"/>
<circle cx="39" cy="104" r="20" fill="#173345" stroke="#618595"/>
<path d="M33 87h12v11h11v12H45v11H33v-11H22V98h11Z" fill="#091c2a" stroke="#668796"/>
<path d="M36 95l3-4 3 4M36 113l3 4 3-4M30 101l-4 3 4 3M48 101l4 3-4 3" fill="#8badb5"/>
<use href="#dial" x="336" y="112"/><use href="#dial" x="354" y="96"/>
<rect x="333" y="148" width="26" height="21" rx="4" fill="url(#slots)"/>
<circle cx="39" cy="54" r="4" fill="#102c3a"/><circle cx="39" cy="54" r="2" fill="#69ffd0"/>
<g fill="none" stroke="#9cced0" stroke-width="1.4" stroke-linecap="round">
<path d="M29 156h20l-4 6H33ZM39 145v11m-4-6h8M28 166q3-3 6 0t6 0t6 0t6 0"/>
</g>
<path d="M337 54h16m-13-4h10m-6-4h2" stroke="#f2bf6a" stroke-width="2"/>
</g>
<path transform="translate({shine} 0)" d="M87 24h38l-5 4H82ZM237 192h47l-3 2h-47Z" fill="#c7fcff" opacity=".28"/>
"##
    )
}

fn svg(screen: &str, view: Option<i32>) -> String {
    let (w, h, x, y, title, frame) = match view {
        Some(direction) => (
            384,
            220,
            72,
            30,
            "Night Ferry Dispatch, host showcase",
            surround(direction),
        ),
        None => (
            240,
            160,
            0,
            0,
            "Night Ferry Dispatch, ARM replay",
            String::new(),
        ),
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {w} {h}">
<title>{title}</title>
{frame}<g transform="translate({x} {y})">
{screen}
</g>
</svg>
"#,
        w * 3,
        h * 3
    )
}

// Read back our narrow rectangle vocabulary, independently of the encoder.
// Every coordinate must be covered exactly once, including the last column.
fn read_screen(screen: &str) -> Vec<u16> {
    let mut pixels = vec![u16::MAX; 240 * 160];
    for path in screen.lines().filter(|s| s.starts_with("<path ")) {
        let (fill, data) = path
            .strip_prefix("<path fill=\"#")
            .unwrap()
            .split_once("\" d=\"")
            .unwrap();
        let color = u32::from_str_radix(fill, 16).unwrap();
        let bgr = ((color >> 19) | ((color >> 11 & 31) << 5) | ((color >> 3 & 31) << 10)) as u16;
        for rect in data.strip_suffix("\"/>").unwrap().split_terminator('Z') {
            let (x, tail) = rect.strip_prefix('M').unwrap().split_once(' ').unwrap();
            let (y, tail) = tail.split_once('h').unwrap();
            let (width, end) = tail.split_once("v1H").unwrap();
            assert_eq!(x, end);
            let x: usize = x.parse().unwrap();
            let y: usize = y.parse().unwrap();
            let width: usize = width.parse().unwrap();
            assert!(width > 0 && x + width <= 240 && y < 160);
            for pixel in &mut pixels[240 * y + x..240 * y + x + width] {
                assert_eq!(*pixel, u16::MAX);
                *pixel = bgr;
            }
        }
    }
    assert!(!pixels.contains(&u16::MAX));
    pixels
}

#[test]
fn compare_views() {
    let rom = image();
    let game = Machine::play(&rom, &[16, 1, 4, 1]);
    assert_eq!(game.bus.display, 0x403);
    assert_eq!(game.bus.pixels[136 * 240 + 100], 0x03ff);
    let screen = display(&game.bus.pixels);
    assert_eq!(read_screen(&screen), game.bus.pixels);
    let mut changed = game.bus.pixels.clone();
    changed[0] ^= 1;
    assert_ne!(read_screen(&display(&changed)), game.bus.pixels);
    let mut views = Vec::new();
    for (name, view) in [
        ("native", None),
        ("fixed", Some(0)),
        ("left", Some(-1)),
        ("right", Some(1)),
    ] {
        let text = svg(&screen, view);
        assert!(text.ends_with(&format!("{screen}\n</g>\n</svg>\n")));
        assert!(!views.contains(&text));
        let file = Path::new("docs/captures").join(format!("{name}.svg"));
        if std::env::var("FERRY_REFRESH").as_deref() == Ok("1") {
            std::fs::write(&file, &text).unwrap()
        }
        assert_eq!(
            std::fs::read_to_string(file).unwrap().replace("\r\n", "\n"),
            text
        );
        views.push(text);
    }
}
