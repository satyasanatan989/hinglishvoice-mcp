use std::{fs, io::Write, process::Command};
#[test]
fn voicebox_import_checks_permission_and_preserves_profiles() {
    let dir = std::env::temp_dir().join(format!("hv-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("sample.wav");
    let mut writer = hound::WavWriter::create(
        &source,
        hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for i in 0..64000 {
        writer
            .write_sample(((i as f32 * 0.1).sin() * 8000.) as i16)
            .unwrap();
    }
    writer.finalize().unwrap();
    let path = dir.join("profile.voicebox.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    zip.start_file("samples/test.wav", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(&fs::read(&source).unwrap()).unwrap();
    zip.finish().unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_hinglishvoice"));
    cmd.env("HINGLISHVOICE_HOME", &dir).arg("import").arg(&path);
    assert!(!cmd.output().unwrap().status.success());
    let profile = dir.join("voices/voice-narrator.wav");
    assert!(!profile.exists());
    let result = cmd.arg("--consent").output().unwrap();
    assert!(result.status.success(), "{:?}", result.stderr);
    let data = fs::read(&profile).unwrap();
    let wav = hound::WavReader::new(&data[..]).unwrap();
    assert_eq!(wav.spec().sample_rate, 24000);
    assert_eq!(wav.duration(), 96000);
    assert!(!cmd.output().unwrap().status.success());
    assert_eq!(fs::read(profile).unwrap(), data);
    fs::remove_dir_all(dir).unwrap();
}
