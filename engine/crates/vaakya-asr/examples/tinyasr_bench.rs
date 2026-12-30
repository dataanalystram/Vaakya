// usage: tabench <model.tzf> <silero_vad.onnx> <lang> <beam> <wav...>  -> one JSON line per wav
use std::time::Instant;
fn wav16(p: &str) -> Vec<f32> {
    let b = std::fs::read(p).unwrap();
    let mut i = 12;
    let (mut data, mut ch) = (&b[0..0], 1u16);
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let n = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        if id == b"fmt " {
            ch = u16::from_le_bytes(b[i + 10..i + 12].try_into().unwrap());
        }
        if id == b"data" {
            data = &b[i + 8..(i + 8 + n).min(b.len())];
            break;
        }
        i += 8 + n + (n & 1);
    }
    data.chunks_exact(2 * ch as usize)
        .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
        .collect()
}
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    let mut m = tinyasr::Models::load_file(&a[1], &a[2]).unwrap();
    m.set_threads(2);
    eprintln!(
        "load_s={:.2} langs={:?}",
        t0.elapsed().as_secs_f32(),
        m.langs()
    );
    let beam: usize = a[4].parse().unwrap();
    for w in &a[5..] {
        let pcm = wav16(w);
        let t = Instant::now();
        let mut tr = tinyasr::Transcription::new(&m, &a[3], beam).unwrap();
        tr.push(&pcm);
        tr.finish();
        let mut words = vec![];
        for piece in tr.by_ref() {
            words.extend(piece);
        }
        let secs = t.elapsed().as_secs_f32();
        let text: String = words
            .iter()
            .map(|w| {
                if w.join {
                    w.text.clone()
                } else {
                    format!(" {}", w.text)
                }
            })
            .collect();
        let first = words
            .first()
            .map(|w| format!("[{:.2},{:.2}]", w.start, w.end))
            .unwrap_or("null".into());
        println!("{{\"file\":\"{}\",\"audio_s\":{:.2},\"asr_s\":{:.3},\"hyp\":\"{}\",\"first_word\":{}}}", esc(w), pcm.len() as f32 / 16000.0, secs, esc(text.trim()), first);
    }
}
