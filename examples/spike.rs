fn main() -> anyhow::Result<()> {
    let mut m = psanim::Movie::load(
        &std::fs::read_to_string("target/audit/jolly-talking.ps")?,
        &Default::default(),
    )?;
    let start = std::time::Instant::now();
    for i in 0..m.meta().frames {
        m.render_frame(i)?;
    }
    println!("{} frames in {:?}", m.meta().frames, start.elapsed());
    let mut m = psanim::Movie::load(
        "<< /Size [320 180] /Duration 2 >> animation /scene { 1 setgray /x signal 20 80 80 rectfill } def",
        &Default::default(),
    )?;
    let a = m.render_at(0.)?.premultiplied.to_vec();
    m.set_signal("x", 150.);
    assert!(a != m.render_at(0.)?.premultiplied);
    assert_eq!(psavatar::clock(22050, 44100), 500000);
    Ok(())
}
