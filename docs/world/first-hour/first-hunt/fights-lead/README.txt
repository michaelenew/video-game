All at commit 8dfc57f (detached), game = ./scripts/game-bin.sh (release, 5 min build). Tapes made by the scripted pilot (no edits, no compositing):
  target/release/examples/harrow_exchange -- Champion pilot 1 /tmp/claude-0/s/467697656119/scratchpad/work/Champion.replay   (same for Elementalist)  [built with ./scripts/cargo.sh build --release -p hunt --example harrow_exchange]
Pictures: Xvfb :91/:92 1280x760x24; DISPLAY=:91 WGPU_BACKEND=vulkan SHOT_PREROLL=<pre> SHOT_REC=<from>,<to>,<step> SHOT_OUT=<dir>/f target/game-bin --replay <tape>
Frame numbers = sim frames of the tape (trace in /tmp/claude-0/s/467697656119/scratchpad/work/*.trace). Bevy shots omit egui: no damage numbers.
01_warning_charge.png  Champion, pre=1230 rec=1250,1260,5 (frame 1250): charge warning (frame 1209-1274), head dropped facing us, violet lane. CLEAN but animal small (19 m) and fighter stands in the lane. 01b = 4x crop.
02_warning_stomp.png   Champion, pre=1650 rec=1690,1800,2 (frame 1736): Stomp warning end; animal rears, frill up. CLEAN.
02b_warning_rearslam_elementalist.png  Elementalist, pre=1680 rec=1700,1800,4 (frame 1748): rear-slam warning, reared up, head-on. CLEAN, clearest.
03_blow_turned.png     Champion frame 1698 (same run as 02): hit lands during Stomp WARNING (guarded, 2 dmg), frill up, head high. CLEAN.
04_blow_full.png       Champion frame 1792: hit in the Stomp OPENING (12 dmg), head low, frill down, slash arc visible. CLEAN.
05_opening.png         Champion frame 1760: Stomp recovery (open from 1743), head and frill lowered, fighter beside it. CLEAN.
06/07 cap_snap_before/after  Elementalist, pre=1840 rec=1884,1900,1 (frames 1893, 1894): RearSlam opening ends at 1894 (cap 20%); frill leans down at 1893, stands up at 1894. Fighter model is ghosted and her orange pillar overlays the animal; 07b = 3x crop of 1893/1894/1898. PARTLY clear (obstructed).
08_step_back.png       Champion, pre=2080 rec=2120,2480,4 (frame 2408): after TailSweep recovery, walking away (gap 2.6 to 5.4 m, frames 2400-2440), head up, frill up. 08b frame 2448. CLEAN.
film.mp4               same run as 08, frames 2120-2480 step 4, 15 fps, 91 pictures = 6.1 s. Shows Shake (open 2133), TailSweep warning 2173, swing 2211, opening 2224, hits 2254-2386, step back 2400-2440, next warning 2488. Camera follows the pilot and swings about (pilot turns a lot). Dodge is not clearly framed.
