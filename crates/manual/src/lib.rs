//! Everything you can type, in one place.
//!
//! This is the **single source of truth** for controls, flags and environment
//! variables — not a document *about* them. A test checks that every key the
//! game actually handles appears here, and the browser build's controls panel
//! is generated from the same tables. A help text maintained separately from the thing it
//! describes is wrong within a month, and wrong help is worse than none: it
//! sends you looking for a feature that moved.
//!
//! No dependencies, so `cargo run -p manual` answers in the time it takes to
//! compile a few hundred lines rather than a graphics engine.

/// One thing you can type, and what it does.
pub struct Entry {
    /// What you type.
    pub invocation: &'static str,
    /// What it does, in one line.
    pub what: &'static str,
}

pub struct Section {
    pub title: &'static str,
    pub blurb: &'static str,
    pub entries: &'static [Entry],
    /// Does this section describe something you can do in the browser build?
    ///
    /// **Declared, not inferred.** Every section has to answer, the way every
    /// move has to declare how it is aimed, because the alternative is a rule
    /// like "sections whose entries start with `cargo`" that is true until
    /// somebody writes a section it is not true of. What the browser cannot do
    /// is a short list -- a command line, a file, a peer -- and it is a list
    /// that changes, so it is written down rather than guessed at.
    pub in_browser: bool,
}

const fn e(invocation: &'static str, what: &'static str) -> Entry {
    Entry { invocation, what }
}

pub const SECTIONS: &[Section] = &[
    Section {
        title: "Running it",
        in_browser: false,
        blurb: "Rust 1.85+. Everything runs from the workspace root.",
        entries: &[
            e(
                "cargo run -p game",
                "The prototype: 3D arena, two fighters, live frame data.",
            ),
            e(
                "./scripts/dev.sh",
                "Full development mode: hitbox wireframes and the Oven, both open. Passes extra arguments through.",
            ),
            e(
                "cargo run -p game -- --dev",
                "The same, if you would rather not use the script.",
            ),
            e("cargo run -p game -- --help", "This text. `-h` also works."),
            e(
                "cargo run -p game -- --p1 <class> --p2 <class>",
                "Pick classes. Matched loosely: bulwark, champion, reaver, elementalist, blood, dual.",
            ),
            e(
                "cargo run -p game -- --players <n> --p3 <class> --p4 <class>",
                "Two to four fighters. More than two is for a room of friends (--room, --join, or players= in a page's link): everybody opens the same link, the match starts when all of them are in, and whoever was in the room longest is player one. Versus with three or four is everybody against everybody, last one standing; a hunt takes all of you. One keyboard drives two seats, so on its own a third and fourth fighter stand still. --peer is always two.",
            ),
            e(
                "cargo run -p game -- --bot <level>",
                "Start against the sparring bot: beginner, easy, normal, hard or expert. 5, 6 and 7 switch to it in game; the Esc menu has all five.",
            ),
            e(
                "cargo run -p game -- --record",
                "Save a replay on its own at the end of every round, to the replays folder, named for the fight (ridgeback-champion-3412f-9c1a.replay). Y and the Esc menu's Save replay do the same for any moment. A replay is the fight's start and every frame's inputs, a few kilobytes a minute, exact: cargo run -p hunt --bin replay -- <file> judges it the way fight judges the scripted hunter, and says whether this build reproduced the fight bit for bit.",
            ),
            e(
                "cargo run -p game -- --replay <file>",
                "Play a replay back in the game: both seats' inputs come off the file and the camera follows the look it recorded, until it runs out and the controls are yours. A desktop only -- a page has no file to open. It has to be the build and the tuning the replay was made on, or the fight goes somewhere else from the same inputs; the file names both.",
            ),
            e(
                "cargo run -p hunt --bin duel",
                "Play the sparring bot against itself, every pairing, and count throws, hits and rounds. --level and --against set the two sides.",
            ),
            e(
                "cargo run -p game -- --hunt [creature]",
                "Start a hunt instead of fighting each other: the Ridgeback, or any creature that is built, by name, in its own arena. H switches either way in game, and Shift+H steps to the next creature. --hunt gnawers is the first pack creature: six knee-high biters and the Big One, in the Commons. --hunt hornback is a herd of eight cows and a bull in a meadow of boulders: stand a rock behind you and the charge stuns itself on it. --hunt hornback-escort is its crossing: walk a cart along a road the herd migrates over. --hunt mireback is the toad that takes the floor away: tar, fire, slag to climb its back by, and braziers to kick over, in the Mire. --hunt sandmaw is the worm that hunts by ear, in the Pan: it hears your footfalls and landings and feels you close, comes up where it heard you, and is only there when it stands -- make a noise where you want it, stand still to vanish, and beach it to climb its back. --hunt pair is two big cats that hunt as one, in the Den: one holds your front while the other goes where you are not looking -- keep both on screen, read the tail before you dodge a coil, dodge toward a pounce and across an ambush lane, and wait out the twin pounce until they leave the ground so they land on each other. --hunt broodmother is the spider and her clock, in the Hollows: six sacs on her back swell pale to red and burst into brood, a burst one grows back and a popped one never does, and the screech always leads to the slam that lays her sacs on the floor -- the window to pop them. --hunt veilstalker is the animal you never see, in the Ashwood: read what it touches -- three-toed prints in the snow and glowing in the ash, its breath, ripples in the stream -- and the paint your hits leave on its hide for six seconds; a decloak with no fresh prints under it is a mimic, so do nothing; walk out of the spear's lane and the pounce's circle, jump the rake, get a trunk between you and the quills, leave its smoke, and tip a brazier across its trail: fire makes it panic, and a hide hit enough stays mottled for good. --hunt mantis is the duellist, in the Shrine: it guards its front, parries what it sees coming -- late, through eyes fifteen to twenty frames behind -- coils and lunges when you commit, and takes a Ready stance against a move you keep throwing into its guard, marked as notches on its blades; break its guard inside its hold with an unblockable, hit its recoveries, and go round the side whose blade you broke. --hunt galewing is the raptor that lives where you cannot reach, on the Cliffs: dodge the Stoop at the hit and hit its wings while it is on the floor, crouch under the talon pass or swing at the wing going over, get into a stone's lee from the Downwash, leave the feather lane sideways, climb the tower while it rests on the perch -- and when it gathers itself to lift, choose: jump off, or ride it into the sky, brace on the spine through the wingbeats and the roll, and step off at the low swoop. Break a wing and it cannot climb; break both and it never flies again. --hunt siegeshell is the colossus built for two, in the Last Valley: a forty-metre shell on six tower legs walking to a town wall, and the walk is the clock -- jump the footfall ring on every beat, break two ankles on one side so it stumbles and its broken legs lie as a stair, climb to the crown while it is down, brace through the shrug and jump the shiver, and break its three anchors before it reaches the siege line and its beam breaches the wall twice; one of you on the legs and one at an anchor opens it. --hunt gnats is the dev pack: six small bodies and a queen, the critter machinery with nothing of its own. --hunt sentinel is the dev creature for the floor, the senses and the defended things: one of each hazard on the floor, a cone it sees in, a ring of noises it hears (F1 draws them), and in --arena range a gate and a cart. Neither dev species is in the Shift+H cycle or the trophy list; --hunt is the way to them. docs/design/review.md has every fight, how to start it and what to try first.",
            ),
            e(
                "cargo run -p game -- --arena <name>",
                "Fight in another arena: proving_ground (the default), a jump course (stair, causeway, spiral, falls, slalom, fork, spire, gulf, reach), lab (a dev arena for measuring movement: cargo run -p sim --bin envelope plays every class in it), or range -- a 240 m dev arena with one of everything an arena can have: sand, snow, a 12 m tower, a cave under a vault. With --hunt, the creature comes too.",
            ),
            e(
                "cargo run -p game -- --range <name>",
                "Start in the valley, walked into one of its creature ranges by name (Wood's Edge, Sky Shrine, ...: crates/sim/src/valley/ranges.rs): its hunt begun and its egg lying behind it. Walk into the egg to pick it up -- the creature then will not stop until you beat it -- walk into the trophies a beaten creature drops, and crouch beside your morph (the small thing at your heel) to feed it: an egg makes it that creature's young, a trophy grows it a generation. The lines at the bottom left say what you carry and what your morph just became.",
            ),
            e(
                "cargo run -p game -- --hunt <creature> --temper <n>",
                "Start the hunt at a temper, 0 to 3, whatever you have earned, and let T offer every temper. A temper is the same creature cleverer: it glances more often, leads you further, picks its best move more surely, and stays methodical as it tires. Its health and its hide do not change.",
            ),
            e(
                "cargo run -p game -- --port <n> --peer <ip:port>",
                "Peer-to-peer against someone else, on a LAN or wherever their address reaches. Rollback netcode, no server. Both of you start it with the other's address; --port defaults to the peer's port, and the same port on both machines is fine. The two say hello before the match: whoever started first is player one, and two different builds or two different --p1/--p2/--arena are refused rather than desynced. You practise while you wait; restarts, class changes, pausing and stepping are off for the match.",
            ),
            e(
                "cargo run -p game -- --join '<link>'",
                "Join a friend's room from the desktop: paste the link their page made, quoted, and it plays exactly as opening the link would -- the same room, classes and arena, through the same public brokers, over the same WebRTC connection. A desktop and a page meet as two pages do, so either can have made the room. It must be built from the commit the page was deployed from (the page's footer names it), or the room says the builds differ. Flags typed beside it win over the link's.",
            ),
            e(
                "cargo run -p game -- --room <name> --key <secret> [--broker <url>]",
                "The same, spelled out: --join is these, unpacked from the link. --key is the part after #key= in it, which seals the room: the brokers carry notes they cannot read, under a name that is not the room's. --broker <url> meets through one MQTT broker instead of the public three (ws:// for one on this machine). --board tabs is the browser's alone. --page <url> is the page a room made on this desktop links to (the published one by default), for a room on another deploy. --delay <frames> (?delay= in a page) holds your own inputs back that many frames, trading rollback for delay on your side only; the default is none, so online feels like local play.",
            ),
            e(
                "cargo run -p game --release -- --profile",
                "A frame-cost readout every two seconds, to the terminal: frame time, how many entities there are and how many meshes are on screen, and -- where the driver can time its own work -- what each render pass cost the GPU and how many triangles and pixels it drew. Beside it, the knobs that let one build be measured at several render settings: --cascades <n> and --shadow-reach <m> set the sun's shadow cascades (Bevy's defaults are 4 to 150 m), --shadow-map <px> the shadow map's size (2048), --shadow-filter hard|gaussian how its edge is softened (gaussian, thirteen taps a pixel; hard is one), and --no-outline, --no-fxaa, --no-prepass and --no-wash (a painted look's screen pass) take a pass over the finished picture away, so its cost is what the frame time drops by. --casters no-giants takes the grown giants' wood out of the shadows and --casters moving everything that stands still, leaving the fighters and creatures, and --no-shadow-lookup lights the still world without reading the shadow map: together, what a baked shadow would save. In the valley the still world's shadow is drawn once rather than every frame (docs/design/architecture.md, The still world's shadow), and the readout counts how many times it has been drawn: a count that climbs while nothing moves is something asking for it every frame. --no-still puts the still world back in the cascades, for the before and after. On the Underfall (--underfall), --no-growth leaves its trees, bushes and reeds undrawn and --no-cover its grass, so what each costs is a difference of runs. On the roofed Underfall, --no-crystals leaves the crystals undrawn, --no-glow takes the light they give the ground (and the daylight over the roof) away, and --no-crystal-lights the pool of point lights they give the fighters, so the three costs are differences of runs. --no-growth-fade draws both forms of every plant whole (the near and the far, which otherwise hand over by the plant's own distance), to see the double drawing the fade removes. --one-light draws the outdoors by the sun alone, with the sky's fill lent to the ambient, which is all a browser can draw: with --no-still --cascades 1 it is a page's light on the desktop, for judging it without building the page. --no-vsync stops waiting for the screen, so a saving shows in the frame time rather than vanishing under the 16.7 ms a vsynced frame always takes. Twelve seconds in, and again a minute in, it lists the heaviest meshes in view and the heaviest casting shadows, with how many copies, how far away and what they hang off, which is what says where a pass's triangles come from. Every frame over twice its neighbours' median and over 25 ms is printed with where fighter one was (`hitch 84.1 ms (median 16.6) at x y z, frame n`), so a stall going up through a hole says where. Every GPU pipeline is printed the moment it is asked for, with what it was specialised on: a pipeline is compiled the first time something needs it, and one asked for minutes into a fight is a hitch the warm-up (game::warm) missed. --sync-pipelines compiles every pipeline on the frame that asks for it, as a browser and macOS always do, so that hitch can be seen on any machine. --quit-after <s> leaves cleanly after that many seconds, so a build with bevy/trace_chrome writes its trace. scripts/profile.sh runs it headlessly under lavapipe. What was found with it is in docs/design/architecture.md under The frame budget.",
            ),
            e(
                "cargo run -p game --release -- --pretty",
                "The game as pretty as it has yet been made: the world in the brushed look, the cast painted over (--painted-cast) and the creatures' grown bodies, all at once. On the web it is ?pretty. It costs more than the plain picture, which is why it is asked for rather than the default; --look <name> beside it paints the world in another look instead. The switches below are the pieces, for trying one at a time.",
            ),
            e(
                "cargo run -p game --release -- --look brushed",
                "Paints the picture in one of the looks built in docs/design/painting.md. They are opt-in: the game is plain by default until a painted look is cheap enough to carry. brushed is Guild Wars 2's broad strokes (crisp near, painted far, strokes that follow paths and slopes, colour that follows the land's contours); the others are painted (soft painted tones, violet shade, coloured haze, cut stones), depths (the same in one blue hue, in layers), wash (watercolour on paper). On the web it is ?look=brushed; there only the surface half of a look is drawn, since the rest reads a depth buffer the browser build cannot. The brush's strokes are placed once per tile of land and drawn as splats, a pass of their own, which is what keeps the brush the same size on the screen for the cost of a particle pass; --exact <m> instead works the brush out at every pixel within so many metres and reads baked sheets beyond, --exact 999 at every pixel everywhere (the reference the splats are measured against), and --exact 0 the sheets everywhere. The look's brush is worked out at a share of the screen's resolution that the game lowers whenever a frame runs over a sixtieth of a second and raises again when it has room, so a slow machine paints with a coarser brush rather than dropping frames; --smear <share> fixes the share (1 the whole resolution, 0.5 half).",
            ),
            e(
                "cargo run -p game --release -- --introfilm",
                "A developer's flag: draws the intro cutscene's first pass (docs/world/intro/script.md, Scene 2) as numbered pictures at 15 a second, then exits. INTRO_FROM and INTRO_TO film a stretch in seconds, INTRO_STILLS takes a list of moments instead, INTRO_OUT names the files. INTRO_CUT=0 gives the single take in place of the cut film, INTRO_SHEET=1 takes one still from the middle of every shot, INTRO_BIG=1 draws at 960 by 540 instead of 640 by 360, INTRO_CHECK=1 runs the action without drawing it, INTRO_PROOF=1 lines the cast and the cart up to be looked at, INTRO_BODY=<u> draws the quarry's reveal that far along and INTRO_CAVE=<u> the cave under the ground that far open. SHOT_BARE=1 hides the screen furniture.",
            ),
            e(
                "cargo run -p game --release -- --painted-cast",
                "The Shadow Reaver, the Champion and the Blood mage painted over: brushstrokes riding their clothes, each one a point on the skin carried by the skeleton and drawn square to the eye, so the brushwork moves with the body and never slides or squashes as they turn. Clothes only for now, and at a hem or a cuff a stroke frays past the edge like a cloak turning to flame. The other classes are drawn as without it. The reasoning and what was tried is docs/design/exploration/0025_painted_in_motion.md.",
            ),
            e(
                "cargo run -p game --release -- --grown-creatures",
                "Draw the Ridgeback's body grown by rule from its species table, rather than the body sculpted by hand that is its target (art/ridgeback/build.py): the parts made fuller than their boxes, a carapace grown off the skin wherever the table says armour and parting round the weak points, spines, horns, claws and quills by rule, and the fine detail -- creased hide, pitted stone, a glowing lava crust on the soft places -- worked out in the skin's shader. To compare the two; docs/design/exploration/0030_a_target_body.md. The grown body also stands in for the sculpted one in the moment before its file has loaded.",
            ),
            e(
                "cargo run -p game --release -- --box-creatures",
                "Draw every creature as the boxes the simulation collides against, as they were before the Ridgeback's body was grown over its skeleton: one smooth skinned body from its parts, a hide painted by rule (a darker back, a paler belly, bands, armour plates), and its weak points left glowing on it. Its boxes are what you hit and stand on either way; F1 draws them.",
            ),
            e(
                "cargo run -p game --release -- --underfall --box-brackenmaw",
                "Draw the Brackenmaw as the boxes the simulation collides against, as it was before its body was grown (docs/world/creatures/brackenmaw.md; crates/game/src/brackenmaw.rs): to compare, and to measure what the body costs. --box-creatures does it for every creature, the herd's waders too.",
            ),
            e(
                "cargo run -p game --release -- --underfall --box-bred",
                "Draw the Underfall's bred creatures as the boxes the simulation collides against, those with a grown body too (crates/game/src/bredskin.rs): to compare, and to measure what the bodies cost.",
            ),
            e(
                "cargo run -p manual",
                "This text, without building the game.",
            ),
            e(
                "cargo run -p manual -- --html",
                "The browser build's controls panel, from the same tables. Only the web build script calls it.",
            ),
        ],
    },
    Section {
        title: "In a browser",
        in_browser: true,
        blurb: "The same build. Play a friend with a link; the query string does what the flags do.",
        entries: &[
            e(
                "./crates/web/build-game.sh",
                "Build the page. Writes target/web, which is what GitHub Pages serves.",
            ),
            e(
                "?room=<name>",
                "Play a friend: the page's Play with a friend button makes one, and you send them the link. Both of you open it, and the two pages find each other through free public message brokers and then connect directly (WebRTC) -- no server of ours, and nothing of the match goes through anyone else. The link ends in #key=, a random secret that seals the room: the brokers see only notes they cannot read, under a name that is not the room's. A friend on a desktop joins the same link with --join. Whoever opened it first is player one; the classes and arena are the link's, so put ?p1=, ?p2= and ?arena= in it before you send it -- or change class once you are in, with Tab. You practise while you wait. Some networks, often mobile data, will not take a direct connection; the page says so.",
            ),
            e(
                "?room=<name>&board=tabs",
                "The same, between two tabs of this browser and nothing else: the room is a BroadcastChannel instead of a broker. For trying it alone, and for the smoke test.",
            ),
            e(
                "?room=<name>&broker=<url>",
                "The same, through one MQTT broker of your choosing instead of the public three: a wss:// URL that takes WebSocket connections (ws:// for one on this machine). Both of you need the same one.",
            ),
            e(
                "?p1=<class>&p2=<class>",
                "Pick classes, the same names the flags take. What you choose is yours for that game.",
            ),
            e(
                "?hunt or ?hunt=<creature>",
                "Start a hunt: the Ridgeback, or any creature that is built, in its own arena -- gnawers, hornback, hornback-escort, mireback, sandmaw, pair, broodmother, veilstalker, mantis, galewing, siegeshell. H switches either way in game, and Shift+H steps to the next creature.",
            ),
            e(
                "?arena=<name>",
                "Fight in another arena, exactly as --arena does: proving_ground, range, lab, or a jump course -- stair, causeway, spiral, falls, slalom, fork, waterfall, spire, gulf, reach.",
            ),
            e(
                "?temper=<n>",
                "Start the hunt at a temper, 0 to 3, exactly as --temper does, earned or not.",
            ),
            e(
                "?bot=<level>",
                "Start against the sparring bot: beginner, easy, normal, hard or expert.",
            ),
            e(
                "?dev",
                "Hitbox wireframes and the Oven, both open, exactly as --dev does.",
            ),
            e(
                "?scale=<n>",
                "How many pixels the picture is drawn at for each pixel of the page. 1 by default, even on a screen that has two or three, because a frame in a browser is paid by the pixel: ?scale=2 is sharper on such a screen and about four times the work.",
            ),
            e(
                "?shot_frame=<n>",
                "Any environment variable, spelled in the URL. Upper or lower case, dashes or underscores.",
            ),
            e(
                "Bake, and the hub's Save",
                "Both say so and stop: there is no checkout behind a web page. Tune live, then bake from a clone.",
            ),
        ],
    },
    Section {
        title: "Fighting",
        in_browser: true,
        blurb: "Camera-relative: W is away from the camera, not along a world axis.",
        entries: &[
            e("Mouse", "Aim. Where you look is where you are pointed."),
            e(
                "The front screen",
                "What the game opens on when it is started with nothing asked for: Play (a recruit in the Underfall, with a little morph at heel that every part you feed it changes), Courses (every class's challenge courses, each with your best time and the hunter's; one click starts one), Hunts (any creature, temper and class), Versus (any stage and class, against a bot), With a friend, More (the valley, and a hall to learn each class) and Settings (mouse speed, field of view, sound, dev mode). Back, or Esc, goes up one.",
            ),
            e(
                "--picked, ?picked",
                "The class was chosen already: a versus fight does not open with the twelve-second pick, nor hold one between rounds. The front screen's Versus starts a match this way; a room's link never does.",
            ),
            e(
                "--front <screen>, ?front=<screen>",
                "Open on a screen of it: characters, courses, hunts, versus, friends, more or settings; nothing after it is the first one, and paused is the one Esc brings up in a game.",
            ),
            e(
                "--hits <how>, ?hits=<how>",
                "How a hit is shown: both, body, stream, rise or off; both without it. stream throws a number off whatever you strike -- it starts big, hops about the body's height, drifting to the right, and shrinks away, all in one stream and sized to the creature as it is seen, a heavy one orange and hanging at the top, the one that kills red -- keeps a yellow running total over the creature's bar while hits keep landing, thins the creatures' bars and keeps them off your own fighter; the crosshair warms to amber for a moment for a hit. body has the struck body show it, both does both, rise is stream's numbers going straight up with no total, as they first were, for comparison, and off is as it was before.",
            ),
            e(
                "Characters",
                "Give your recruit a name and shield. Keep and play saves them on this device. Pick their name to play again. Choose a class at the summit to save your place at Harrowgate with your companion. Story on its own starts a guest run.",
            ),
            e(
                "Click / Esc",
                "Capture the mouse, and release it. Esc stops the game and brings up its menu: Back to the game, Start again, Friends, Settings, Main menu, and in the valley Travel, to any cairn you have touched. Main menu ends the game you are in and goes back to the first screen, from anywhere. With somebody else in the game it goes on behind the menu.",
            ),
            e(
                "Esc menu",
                "Esc, then Friends: Make a room, which makes a link for the game you are in, and a box to paste a friend's link and Join; while a room is active, how meeting is going, its link with Copy the link, Ready to start, and Leave the room. Versus and Hunt on the front screen make a room for the fight chosen there: With friends. In dev mode there is also Everything else: replays, the training dummy, every stage and size, connection details.",
            ),
            e(
                "Y",
                "Save a replay of the fight so far, without opening the menu: the moment that felt wrong, kept after it happened. On a desktop it goes to ~/.config/arena/replays/ (or the folder ARENA_REPLAYS names), in a browser it downloads; the terminal or the console says where. Online, both players' inputs are on it as they were confirmed. cargo run -p hunt --bin replay -- <file> puts it through the harness, and cargo run -p game -- --replay <file> plays it back in the game.",
            ),
            e("W A S D", "Move, relative to the camera."),
            e(
                "Space",
                "Jump. Hold it to go higher; releasing is final. On the Champion, pressing a weapon inside the first few frames of a jump throws that weapon's takeoff instead of an aerial.",
            ),
            e(
                "In water",
                "Waist deep you wade at three quarters of a walk. Over your head you swim, a little over half a walk, and you still fight: clicks, abilities and a short dodge along the surface, as your class throws them in the air. No jump, no guard, and nothing that drives you up or needs a floor under it. Where your left click needs one -- the Reaver's and the Elementalist's -- it throws the Reaver's ground slash or the Air bolt instead. Swim at a bank or a low stone to climb out.",
            ),
            e(
                "Shift + direction",
                "Dodge, and shift's only job. Airborne, an airdodge — once per jump. It used to also be the attack modifier, and a modifier whose meaning depends on what else your hand is doing is one you cannot trust.",
            ),
            e("Ctrl or C", "Crouch. Ducks overheads, costs you speed."),
            e(
                "J or left click",
                "Poke. The fast one. In the air it hangs you and shoves you the way you are holding. On the Champion it is the sword: tapped, it walks that weapon's whole three-hit string; held down, it is the sword's finisher.",
            ),
            e(
                "Q",
                "The committed attack, on most classes: the class special, slower and heavier, and it slows you to a crawl -- you keep the stick, you lose the jump and the dodge until it is over.",
            ),
            e(
                "K or right click",
                "Guard. The first few frames parry. Three classes spend it instead, none of them having a shield to raise: the Champion's spear, the Dual mage's light, and the Shadow Reaver's shadow -- hers is the one the crosshair aims, so it goes on the hand doing the aiming.",
            ),
            e(
                "U or middle click",
                "The third attack button. Three classes use it: the Champion's is the hammer, the Dual mage's is both her forces linked -- the chain, tapped, and riding it, held -- and the Elementalist's is fire: the pillar on the floor, the carpet in the air.",
            ),
            e(
                "Mouse side buttons (or I and O)",
                "Two more ability buttons, under the thumb of the hand that aims -- so they carry aimed things. Only the Elementalist reads them so far.",
            ),
            e(
                "F and R",
                "Two more ability buttons, under the index finger of the hand that moves -- one row up from D, the way Q and E sit one row up from A and W. They carry things about your own body rather than a place. Only the Elementalist reads them so far.",
            ),
            e(
                "Q",
                "The class special. The fire pillar, the grapple — the move only that class has. The Champion has none: its three weapons are its three clicks.",
            ),
            e(
                "E",
                "The class mechanic. Different on every class: throw the shield, Rush, raise a structure. Three classes put a real ability here instead, with a wind-up you can be punished during — and on the Shadow Reaver it is not even the mechanic, because hers went to right click.",
            ),
        ],
    },
    Section {
        title: "The Champion",
        in_browser: true,
        blurb: "Three weapons on three clicks, a three-hit string where every hit is a free choice of weapon, and a dash that changes what all three of them do. The button is the weapon; the situation picks the move. Reworked 2026-10-12 and unplayed: a braced Rush that opens the string, the beat, tap to combo and hold to finish, six finishers and a momentum meter they spend -- docs/design/exploration/0015_champion_momentum_and_the_charge.md is the design.",
        entries: &[
            e(
                "Left click",
                "Sword. A diagonal cut, corner to corner, and it steps in as it swings. Fastest thing in the class at both ends, and the one you can keep walking during — the move you string with.",
            ),
            e(
                "Middle click (or U)",
                "Hammer. Arc down to the floor. Slow, short, and it staggers longer than anything else — the move you start with.",
            ),
            e(
                "Right click",
                "Spear. A one-armed jab straight ahead. Longest reach in the game, it goes over anyone crouching, and it leaves you standing exactly where you were.",
            ),
            e(
                "Keep swinging",
                "Land a hit and the same three buttons throw the second of three, then the third. Every hit is a free choice of all three weapons, so sword into spear into hammer is an ordinary thing to do. The string flows only while you are connecting: blocked or thrown at nothing, you pay the whole recovery. It ends if you stop for half a second, are hit, block, dodge, or attack out of a Rush. A jump does not end it: an aerial or a jumping attack is the next hit, and with two hits behind you an aerial is the third -- ground, jump, third -- and held, the grand finisher.",
            ),
            e(
                "The third hit",
                "Upcut rises and pops them off the floor. Earthbreaker goes through a guard and throws them up. Whirl sweeps the shaft round your whole body, low, is the only attack in the game that threatens behind you, and shoves them furthest. All three commit your feet. One that lands gives you your Rush back.",
            ),
            e(
                "On the beat",
                "Press the next hit while the last one's impact is still holding both of you still and it is a true link: it hits harder and sticks longer. The window is the weapon's weight -- wide on the hammer, three frames on the sword.",
            ),
            e(
                "Hold a weapon",
                "Tap to string hits; hold to finish. Any hit you pressed for and keep holding, about as long as its wind-up, becomes that weapon's finisher, at any point in the string, and ends it -- aerials too. A press a little long is still the tap, clicking fast never holds (let go once and that hit is a tap), and Rush takes a hold back.",
            ),
            e(
                "Finishers",
                "First or second hit: the sword's Crescent, a blade of light that flies down the crosshair; the hammer's Shockwave, a ring of broken ground that throws up everyone in it and breaks a guard; the spear's Repel, the pole swung all the way round you, which throws everyone near you clear and hurts little. Third hit, the grand finishers: Thousand Cuts, a run through them whose cuts land a beat later; Meteor, a leap that comes down where you are aiming in a crater; Heaven-piercer, the spear thrown to pin whoever it hits, with you rushing after it to tear it out. In the air the Crescent keeps your jump's speed, and the hammer's two slam you straight back down and break the ground where you land. A finisher, or Earthbreaker, meets any blow thrown into it and wins: the blow is spent and whoever threw it is knocked out of it.",
            ),
            e(
                "Momentum",
                "The bar under your health. Every hit that lands fills it -- on anybody, anything -- and a different weapon from the last, a true link and a finisher fill it more. It holds for two seconds, then drains -- but not while you are winding up a hold -- and a hit you take costs a share. The fuller it is, the harder every hit you land. Every finisher spends all of it, whatever is in it, and hits harder, bigger and staggers longer for what it spent; a full bar spent knocks them down. The glow on your weapon is the bar.",
            ),
            e(
                "E",
                "Rush. A fast dash toward the crosshair on one charge, and it cancels any recovery or a hold. It does not end a string. You are braced while you run -- a hit costs you half and does not stop you, one in the last few frames costs nothing, though enough of them will. Run into somebody and the shoulder is the string's first hit: the next click is the second.",
            ),
            e(
                "While rushing",
                "Sword cuts as you run past without stopping the dash. Hammer drags along the floor and takes the legs of anyone you pass. Spear stabs and carries whoever it catches along the rest of the run, or vaults if you are pointing at the floor.",
            ),
        ],
    },
    Section {
        title: "The Dual mage",
        in_browser: true,
        blurb: "Two beings, one dark and one light, that are trying to kill her. Everything they throw comes from behind her, through where she stands, at what she is looking at -- and she gets out of the way, so it lands on whoever is in front of her. So she never stops moving, and she fights at the edge of close range. Every hit she lands fills a bar: the bars are the energy her big spells cost. Nothing about how she moves depends on them. Rebuilt 2026-11-04 and reworked 2026-11-06 and 2026-11-08 from play; docs/design/exploration/0037_dual_mage_the_razor_edge.md is the design.",
        entries: &[
            e(
                "Left and right click",
                "Tapped, a strike of dark (left) or light (right): a ball from behind your shoulder that passes where you stood and finishes straight in front of you six metres out -- landing it right at the end, on the sweet spot, hits half again as hard. You goad it and sway out of its way; holding a direction, you hop that way as it passes you, and keep the speed -- in the air it carries you on like a jump does. The first hop of each jump in the air rises like a second jump. A strike that lands fills a fifth of its own bar, and primes your next hold.",
            ),
            e(
                "Holding a click",
                "A click is a tap or a hold, never both: while you hold it nothing has started, let go and it is the tap, keep it held a sixth of a second and it is that hand's big spell -- if you have a third of its bar to pay for it; without, it is the tap. Thrown just after a strike of yours lands, a hold skips most of its wind-up: strike, then hold. Left held is the storm: on the floor you leap and flip to the spot under your crosshair, in the air you go straight toward it, up as well; the lightning aimed at you comes down where you arrive and leaps to whoever is near, and you carry on through -- the way you came, or the way you hold. Right held is the lance: a great beam from over your right shoulder, through where you stood, to your crosshair, while you lunge clear -- back, or the way you hold.",
            ),
            e(
                "Middle click",
                "Both forces, linked. Tapped, the chain: flung at you from behind, you let it go by and it flies on down your crosshair's line, binding the first body it meets -- and while it is still on them, a second tap yanks them to you. Held, you catch its tail and ride it toward your crosshair -- up, along or down, wherever it points -- through whoever is on the way; jump just as you arrive and you keep the run's speed. A hit with either fills both bars.",
            ),
            e(
                "Left and right together",
                "Annihilation, your way out. Both beings lunge at you at once; you are thrown clear -- back from the way you face, or the way you hold, and off anything you are riding -- and they meet where you were standing. The blast hurts everyone in it but you, and costs nothing. Each spring in one jump carries you less far than the last, every hit you land gives one back, and landing gives them all back. Pressing the second click while the first is still deciding counts too.",
            ),
            e(
                "Q",
                "The Abyss, the dark major. It needs a full dark bar, and spends it: you dash out the moment you press it -- back, or the way you hold, on the floor or in the air -- and a black sun comes down where you stood, pinning, hurting on the tick and cursing everything under it. So press it close.",
            ),
            e(
                "E",
                "Judgement, the light major. It needs a full light bar, and spends it: you dash out on the press, and columns of light come down where you stood, with a field left burning. Thrown where the black sun was, it sets off every curse the sun laid -- the big explosion, and it takes going in twice.",
            ),
            e(
                "The bars",
                "Dark on the left, light on the right, filled only by hits that land -- five strikes fill one. They are energy to spend, not power: nothing you throw is stronger for a fuller bar. A big hold costs a third of its bar, and a major the whole of a full one. They never move on their own -- but let them drift more than a third apart and you burn, faster the further.",
            ),
            e(
                "On your back",
                "The two bars are six wings, three a side, dark on the left and light on the right. A wing appears whole at each third of that bar. Three and three is a mage with both majors ready.",
            ),
        ],
    },
    Section {
        title: "The Shadow Reaver",
        in_browser: true,
        blurb: "Two bodies. The shadow is never away — it is at your shoulder or out on the field — and everything the class does is a function of the line between the two. Her three clicks are the finishers, the throws and the shadow: each has a move on the floor, one in the air and a jump attack with space. Every blade of the shadow's marks a body; only the finishers cash the marks, and each mark is worth more than the last. Reworked 2026-10-10 and 2026-10-12 toward a dashing, spinning-blades feel, and unplayed; docs/design/exploration/0014_shadow_reaver_marks_and_throws.md is the design.",
        entries: &[
            e(
                "The shadow copies you",
                "Whatever you swing, it swings a few frames later for a share of the damage. Held at your shoulder that is a little on everything; sent out, it is a second threat somewhere you are not, and every hit it lands out there marks the target for your next blow to cash.",
            ),
            e(
                "Left click",
                "The finishers -- the only moves that cash the marks, and the marks go off one after another, a small hit each, the fifth a bigger one. On the floor, the Reave: a short dash forward and a cut, and the tip of the blade at the end of the dash is a sweet spot that hits half again as hard. In the air, the Plunge: you stop and dive where you point, never more than forty-five degrees off straight down, and a ring of shadow runs out from where you land. Space and left click is the Gallows, from the floor or the air: a drive up, about seven metres -- at forty-five degrees if you are looking level or down, straight where you point if you are looking higher -- that cuts at the top for the biggest hit you have, and the longest recovery.",
            ),
            e(
                "Middle click",
                "The throws. On the floor, the Shuriken: a blade straight to the crosshair -- and the shadow throws one too, from wherever it is, at the same spot. In the air, the Fan: five blades level across your front, and you stall a moment -- half as long for each Fan thrown again soon after, landing or not. Space and middle click is the Tumble: a flipping jump that throws three blades forward and down -- and in the air, once a jump, it is your double jump. Every one of those blades marks what it cuts.",
            ),
            e(
                "Right click",
                "The shadow. On the floor, send it where you are pointing, fast, and it stops there -- but only onto ground you could walk to: never up a ledge or over a drop. Press again and it moves from where it is to where you point now, dragging an open Guillotine lotus with it. In the air it is the Whirl: the shadow goes where you point, as far as the send, and spins, cutting and marking everything round it; another Whirl moves it. Space and right click is the Rising whirl: a jump and a Whirl. Every send comes home on its own three seconds after it arrives, unless you send it again first; after the dash collects it, it rests for a second before right click sends it again. Right click answers whatever else you are doing: pressed during the tail of another move it cuts that tail short, and pressed a few frames early it is remembered rather than dropped.",
            ),
            e(
                "Q",
                "Guillotine lotus. Twelve blades erupt from the shadow, hang open, and chase it -- so moving the shadow with right click drags them across the arena after it. With the shadow at your heel, the shadow is thrown to where you are pointing as the blades come out.",
            ),
            e(
                "E",
                "Executioner, the committed overhead. It does not cash the marks: that is the finishers' job.",
            ),
            e(
                "Shift + forward",
                "With the crosshair on the shadow, the dodge becomes the dash to it: invulnerable across the gap, and you pick the shadow up when you arrive -- and picking it up throws a burst of blades round you. While the shadow is still flying from a throw you do not need to point at it -- the dodge cancels the rest of the throw and follows it. Straight to wherever it is -- up in the air included -- and only something with no way through at all can refuse it. In the air it is the airdodge that does it, and it costs the airdodge. Pointed anywhere else it is the ordinary dodge.",
            ),
            e(
                "Space, as a dash lands",
                "The dash jump. Pressed in the dash's last few frames, you leave the shadow with three quarters of the dash's speed, in a forward flip a little lower than a jump.",
            ),
            e(
                "Picking it up",
                "Walk onto a shadow standing out on the field and you pick it up, as the dash does -- with the same burst of blades. Nothing brings it home for distance: only its three seconds, or you.",
            ),
        ],
    },
    Section {
        title: "The Elementalist",
        in_browser: true,
        blurb: "Terrain author. Her three clicks are the class: left is earth, middle is fire, right is wind -- each a tap and a hold on the floor, something else in the air, and a jump attack with space. Q and E are the two pushes she uses on what she built. Built 2026-10-09 and unplayed; docs/design/exploration/0008_elementalist_on_three_clicks.md is the direction.",
        entries: &[
            e(
                "Left click",
                "Earth. Raise a stone where the crosshair is -- under your own feet included, and jump as it erupts to ride it up. Clicked out past an edge it stays up at your level; pointed at the floor below, it goes down there. Three on the field; a fourth collapses the oldest. **Hold it past the rise** and the stone stays churning while you crawl; let go and Fissure races from it toward the crosshair, as far as you held for, and the stone erupts at the crack's end. In the air it is Landfall: a plunge that levers a leaning slab out of the floor in front of you.",
            ),
            e(
                "Middle click (or U)",
                "Fire. The fire pillar, planted where the crosshair is; one at a time. **Hold it past the wind-up** and the fire gathers in your hands: you crawl, and letting go lands the pillar's whole burn as one Strike. In the air it is the Fire carpet: a strip of fire laid out in front of you along your look. Fly a Gale down it and the Gale is lit; Updraft into it and it is a Thermal.",
            ),
            e(
                "Right click",
                "Wind. The Air ball: raised on the floor where the crosshair is, growing for as long as you hold, and sent toward the crosshair when you let go. It shrinks as it rolls and everything standing in it goes with it -- you included; jump out and you keep its speed, walk sideways in it (A and D) and you steer it. Off an edge it sinks slowly and keeps carrying you; a wall or a stone knocks it off at an angle and costs it some size. The bigger you let it grow, the faster and further it goes. In the air it is the Gale, a disc that opens as it flies and hits hardest wide; it shoves stones, and through fire it comes out burning.",
            ),
            e(
                "Space + a click",
                "The jump attacks. Space and left click is the earth jump: a jump that brings a stone up with you -- keep going straight and you land on it in the air; off a stone on the floor the stone shatters and you go higher (running, look straight down and left-click to put a stone under your feet, then space and left click at once: the big jump, keeping all your run); off a stone in the air it is driven down to shatter. Space and middle click is the Fire fountain: a burst at your feet and a wash of fire left where you took off. Space and right click is the Updraft: a column of air that lifts you and anyone beside you and keeps your run -- and in the air, holding space, once a jump, it stretches the jump. An Updraft that meets your own fire is a Thermal: much higher, and along the carpet if it was the carpet.",
            ),
            e(
                "Q",
                "The weak push. Bolt: an instant line to whatever the crosshair is on -- it kicks a stone along the line and lights a fire bolt out of a pillar, and passes through people. The same in the air: Q is always the weak push.",
            ),
            e(
                "E",
                "The strong push. Cataclysm: a slow heavy along the same line that breaks a stone into debris or tears a pillar loose as a tornado -- on the floor and in the air alike.",
            ),
            e(
                "F",
                "Cinder spray, standing: a thrown coal that bursts into a cloud of embers -- fire for your shots to fly through. In the air it is Downdraft: a column under you driving you and everything in it down. Land while it blows and the air breaks outward from your feet; land it into fire and a ring of fire races outward instead.",
            ),
            e(
                "Mouse side button B (or O)",
                "Quake, where the crosshair is on the floor. The patch shakes through a slow wind-up: anyone moving through it staggers, anyone standing still is fine. Then it erupts -- damage to everyone in it -- and leaves a stone at its centre.",
            ),
            e(
                "R",
                "Tremor: Quake on your own feet. The same shake and the same eruption, and the stone comes up under you and takes you with it -- the structure jump with a telegraph attached, for when somebody has closed on you.",
            ),
            e(
                "Shift + direction, crosshair on a stone",
                "The dodge breaks through it: the stone is gone as you pass, its slot is free again, and where it stood is rough ground -- burning ground and a cloud of embers, if it was lit. In the air it is the airdodge, and costs the airdodge.",
            ),
            e(
                "Fire on a stone",
                "A pillar cast on a stone, a Cinder spray bursting beside one, or a burning Gale passing one sets it alight for a while. A lit stone burns whoever stands on it, and bursts into burning debris and a cloud of embers when anything shoves or breaks it. Earth builds the field; fire decides who may use it.",
            ),
        ],
    },
    Section {
        title: "The Blood mage",
        in_browser: true,
        blurb: "Whatever she cuts bleeds -- a fighter, a creature, the floor itself -- and where blood falls something grows. Her scythe and her red hand cost nothing; what she grows costs her own health, and the plant holds it as grey on her bar -- it does not fade -- until she reaps it back, or the plant withers and takes it. Every hit you land, and every cut you make in the floor, leaves a pool. Her scythe sows, her spike grows a thorned plant out of a pool, and her scythe reaps it. Everything you throw claims the floor it touches as your ground -- a dark violet stain -- and on your ground every move you start hits half again harder. The loop: cast the scythe's head, raise the pool its bite left, zip in, rend or seize, keep them close so every drop feeds the patch, and reap. Rebuilt 2026-11-04 and again from play 2026-11-06 (the world bleeds); docs/design/exploration/0038_blood_mage_the_world_bleeds.md is the design.",
        entries: &[
            e(
                "Left click: the Red Hand",
                "Her other hand, gloved in her own blood clotted hard -- what she fights with inside the scythe's reach. Tapped, Rend: three blows if you keep tapping, each bigger than the last -- a quick rake, a backhand the other way, and a heavy two-handed rake that knocks them up. Held, the Red claw: crouched and coiled while you hold, the longer the hold the further out along the floor toward the crosshair it lands and the bigger it is -- hold too long and it lands past them -- and it slows what it rakes. Raking one of your plants with the hand feeds it: it grows, lashes harder and further, and starts its life over.",
            ),
            e(
                "Middle click: the spike",
                "The Black spike raises the blood under the crosshair into a spike, up to twenty-two metres away. A pool pays toward its price; on bare ground you pay it all in your own blood. A small pool rises fast, a fighter's in about a quarter of a second, a big one slower. It erupts, launches whatever is over it -- you too -- and stands for fifteen seconds as a thorned plant: solid, a foothold, cover, and every half second it lashes and slows any enemy within two metres of it. It holds what you paid for it until you reap it. Three plants at a time; a fourth replaces the oldest.",
            ),
            e(
                "Right click: the scythe",
                "Tapped, the Sweep: the scythe across your front, strung to three; on the floor it cuts the floor too, leaving a pool to raise. Held, the Cast: you throw the scythe's head itself on its chain -- the haft is all you hold while it is out. It flies on an arc that meets the crosshair and then falls; it tumbles, the chain swinging slack behind it, and bites the first thing it meets or lands on the floor. A fighter it bites bleeds, is slowed and leashed. While the head is out, left click is the chain: tap it and the chain hauls you to the head, picking up speed, carrying your momentum and falling as you go -- stopping beside a fighter or a creature, carrying on past a wall or the floor; hold it to the end and you reel the fighter in hand over hand; let go part way and you rip the head out of them, cutting and staggering them. Right click calls the head home: it is reeled in, slow and then fast, reaping your stains and plants on its line.",
            ),
            e(
                "The shrike",
                "Anyone you reel in on the chain into one of your plants, or knock into one hard, is impaled on its thorns -- pinned there a moment, bleeding -- and the plant drinks what it dealt. Your plants rest a moment after each one.",
            ),
            e(
                "Reaping a plant",
                "The scythe through one of your plants -- the Sweep, the Rising reap or the head dragged home -- breaks it, and its thorns fly on the way the blade was going, a cone about eight metres long, hitting each enemy once for the thorns and all the blood the plant held. What you paid into it comes back to you, never past your grey. Raise is slow and hits where they stand; reap is fast and hits along a line: step off the pool to dodge the raise and you may have stepped into the reap.",
            ),
            e(
                "Space + a click",
                "The takeoffs, from the floor and once in the air. Space and left is the Rising rend, a charge-jump: tapped, a hop and a swipe; held, she crouches, and the longer the hold the further she leaps -- nearly flat, eighteen metres at the most -- with the claw out in front of her the whole way. Space and middle is the Rising spike: a spike out of the blood at your own feet -- a pool if you stand on one, your own blood if not -- throwing you up more than twice as high as a jump. Space and right is the Rising reap: the scythe cut up out of the floor, carrying you more than twice as high as a jump, cutting the floor you leave and reaping any plant in its arc -- but never the one you stand on.",
            ),
            e(
                "E: a heart",
                "A heart is earned: the thin bar under your health fills with every point of damage you deal, and when it is full it burns bright and E plants a heart at the crosshair's spot on the floor, emptying it. A heart is a glowing crimson heart beating over the floor, with a ring of light turning round it: it holds what you paid for it three times over, holds your ground round itself, and every four seconds sends out a thrall made of its own blood. It takes several blows to kill and never fades on its own, and while it stands none of your ground joined to it runs out -- until it falls; three at a time, and a fourth replaces the oldest. Leave one and push forward so nothing can reach it.",
            ),
            e(
                "Thralls",
                "A thrall is a stain on legs, up to six. On your ground it is bigger, hits harder, runs faster and does not bleed out; off it, it drains like a stain. It goes for the nearest enemy on your ground or near it -- a fighter, the creature, a pack's critter -- walking round walls, and with nothing to bite it walks back to your ground. Any one blow kills a thrall, and it falls back into a stain of all the blood it had -- so one that kept its blood crossing your ground leaves a big one: new ground, and something for a spike.",
            ),
            e(
                "Q",
                "Coagulate: every stain of yours near the crosshair slides there and they merge into one.",
            ),
            e(
                "Shift, on your ground",
                "Swim: you sink into your ground, fast and short -- most blows go over you. Let go and you come up; click and you come up as that move, the strong one; jump and you come up jumping; a hit brings you up. Swim off the edge of your ground and you burst out of it. Off your ground, shift and a direction is an ordinary dodge.",
            ),
            e(
                "Walking into a stain",
                "Drinks it, whoever's blood it is -- as much as your grey health can take back. The rest stays on the floor. A pool the floor bled is yours to raise but never to drink.",
            ),
        ],
    },
    Section {
        title: "The Bulwark",
        in_browser: true,
        blurb: "The wall. Every blow taken on the shield is stored in it as weight, and his moves spend it. His three clicks are the strike, the weight and the guard: each has a move on the floor, one in the air and a jump attack with space. His air game is about being thrown -- the shield is a springboard, a sail and a battery. Rebuilt on three clicks 2026-10-10 and unplayed; docs/design/exploration/0012_bulwark_on_three_clicks.md is the design.",
        entries: &[
            e(
                "Left click",
                "The strike. Bash on the floor, the safe poke. In the air, Rebound: a Bash that throws you back off anything it meets -- a body, a wall, a stone, your own planted shield. Space and left click is the Battering ram: a low leap forward, shield first, carrying whoever it meets.",
            ),
            e(
                "Middle click",
                "The weight. Slam on the floor and in the air, where it waits for your feet and counts the fall. Space and middle click is Unload: the shield driven into the floor, and the stored weight throws you upward -- higher the more it held. It spends everything.",
            ),
            e(
                "Right click",
                "The guard, held; its first frames parry, and every blow it takes is weight. Held in the air it is a sail: you fall slowly behind it. Space and right click is the Shield step: the shield is planted where you stand, and you spring off its top -- higher the heavier it is. You have no shield until you call it home.",
            ),
            e(
                "Q",
                "Grapple, the command grab. It beats a guard and loses to a dodge.",
            ),
            e(
                "E",
                "The shield: thrown when it is in your hand, recalled when it is planted -- hitting whoever is in the way home -- and, while it flies, a leap to it. No frames: it happens on the press.",
            ),
        ],
    },
    Section {
        title: "Tutorials",
        in_browser: true,
        blurb: "A hall for each class: the first room says what the class is, how it plays and how it wins; then a room for each click and one for its keys, each move to try once; past those, the advanced rooms, one technique each. Walk into a room to open it. docs/design/tutorials.md has every hall.",
        entries: &[
            e(
                "--tutorial <class>, ?tutorial=reaver",
                "Start in that class's tutorial hall: champion, reaver, elementalist, blood or dual (player one's class with no name). The Esc menu's Tutorials row goes to any of them, and Tab in a hall walks you into the next class's.",
            ),
            e(
                "The checklist",
                "On the right, the room you are in and what to do there. A box is ticked the first time you do a thing; a count beside it says how many times since, so practising is counted too. A move that should strike the dummy waits to see whether it did, and says Hit or missed.",
            ),
        ],
    },
    Section {
        title: "The valley",
        in_browser: true,
        blurb: "Reached from the front screen's More. It starts in Hearth, the walled town at the valley's mouth: walk out of its gates into a world of places joined together, a climb from the river to the Saddle with every creature in a room off the way, and the Ring in town for fighting each other. docs/design/valley.md has the whole map.",
        entries: &[
            e(
                "Walk into a way out",
                "A notch in a wall, a gate, a passage at the end of a reach, glowing: the way on. Both of you walk in and you go on together; one of you alone holds it for two seconds and takes the other along. The line at the top says where it leads.",
            ),
            e(
                "Waystones",
                "The ways up the valley are under waystones, lit by beating the creatures below them: one of the herd and the den opens the Shelves, one of the Pan and the Mire the Pinewood, two of the Pair, the Broodmother and the Ridgeback the Saddle, one of the Galewing and the Veilstalker the Shrine, and the Mantis the Long Valley. Your trophies count, and so do your friend's: the valley is open as far as the more travelled of you has been. Going back down is never shut.",
            ),
            e(
                "Rooms",
                "Walking into a creature's room starts its hunt. Win, and the place goes quiet: walk out the way you came. Lose, and you wake outside at the way you went in.",
            ),
            e(
                "Climbing",
                "Shelves, gaps, traverses along a face, chimneys between two walls -- the jump is all there is to it, and a fall costs what the fall rule says: free to nine metres, twenty-five a metre past that. A long way round always exists. Snow on a top is a cairn: touch it to rest, and if you die you are stood on the last one you touched.",
            ),
            e(
                "Ledges and walls",
                "An edge at your hands catches you when you fall past it or jump short of it: push into the wall to climb up (slowly), away from it to let go, along it to go hand over hand, crouch to slide down the face. Falling beside a wall and pushing into it slides you down it, and a slide is a fall cancelled. Space against a wall, or just off one, jumps off it -- up a little and away -- and some gaps are only crossed that way: a gully between two walls over a drop is a run of jumps from wall to wall. A pale column of air is an updraft: jump into it and it carries you up.",
            ),
            e(
                "The Ring",
                "Through the north door of the town: the one place in the valley the two of you can fight each other, round by round, on the proving ground's floor plan. The training dummy and the sparring bot are player two here when nobody has the second keys. Hop the south wall and walk into the door to leave.",
            ),
            e(
                "1",
                "Your first ability, after the summit choice or in a standalone fight. Aim and tap for Bear, Lever, Twin lance, Vise or Thorns. Commit to the wind-up and recovery. Courses keep their own moves. In dev mode 0 also calls the ability. Press 8 to idle the training dummy.",
            ),
            e(
                "V",
                "Dev mode only (the front screen's More has the valley). Back to the valley: Hearth's square, with what you have beaten kept. From a hunt, a course or a versus match started any other way, this is how you get to the valley. Online, both players go together.",
            ),
            e(
                "--versus, ?versus",
                "Start in the proving ground fighting each other, the way a run started before there was a valley. --arena and --hunt start where they say, as they always have.",
            ),
            e(
                "--cart, ?cart",
                "Start with a shut cart a few metres ahead of player one, on the lab's long open floor (with --arena or --valley, ahead of you wherever those start). It is a war sledge: walk on to it from a jump, take up its hauling line from ahead of its nose and walk, open it from beside its mast and lash yourself there. With --dev the words are keys, below.",
            ),
            e(
                "Home, End and Delete",
                "Dev mode only, with a cart. Home takes up the hauling line from within reach of the nose, or puts it down; End opens the cart from within reach of the mast; Delete lashes you to the mast, or unlashes you.",
            ),
            e(
                "Insert and keypad 1, 2 and 3",
                "Dev mode only, with an open cart, from within reach of an engine or its drum. Insert fires the first iron along your crosshair and keypad 2 the second; keypad 1 cuts the first line and keypad 3 the second. A cut engine is loaded again after a few seconds. --quarry with --cart puts the open cart before the quarry's tail with you at its engines.",
            ),
            e(
                "--open, ?open",
                "Every waystone lit, as if everything had been beaten: for walking the whole valley without the fights.",
            ),
            e(
                "--ambush <metres>, ?ambush=34",
                "Enter the upper bowl on foot as a solo hunter. Start 1 to 40 metres from the burrower, default 24. Try waiting, closing on the exposed tip or striking it from range. The animal can follow a retreating hunter and offer the lure again.",
            ),
            e(
                "--quarry <metres>, ?quarry=24",
                "Start a hunt of the quarry's tail, alone on flat ground, that far from where it lies under it (24 if no number is given). With DEMO=1 the script hunts it.",
            ),
            e(
                "--ride, ?ride",
                "With --quarry: the ride already begun. The tail is stood on its lane with an iron fast in each of two sockets, the cart open behind it, and one of each class that moves lashed to the mast. With --heave as well, the ride is along the line of broken ground, the cart towed down the trench the tail leaves.",
            ),
            e(
                "--scene [luck], ?scene[=luck]",
                "A developer's opening scene: eight scripted hunters fight the quarry's tail, open and haul the cart, and lash to the mast. The camera follows the Recruit's inputs. The shown run uses luck 2; pass a number to try another turn of the tail's luck. The front screen's Story choice keeps its regular start.",
            ),
            e(
                "--first-hunt, ?first-hunt",
                "Start the first small hunt: just out of the town's east gate, with one small animal lying on the meadow over the river, ahead and to the right. Its only attack is a flash of light, told for about a second.",
            ),
            e(
                "--underfall, ?underfall",
                "Start on the Underfall's own map instead of the valley's: the sunken forest under the falls, with its creatures.",
            ),
            e(
                "--heave, ?heave",
                "A place to try broken ground: two fighters on the High Plane beside a line a burrower is about to push up, which sets out again on a restart. Nobody can hurt anybody there.",
            ),
            e(
                "--arena mouth, ?arena=mouth",
                "Start somewhere else in the valley by name: hearth, ring, mouth, bank, shelves, pinewood or saddle.",
            ),
        ],
    },
    Section {
        title: "Hunting the Ridgeback",
        in_browser: true,
        blurb: "H starts a hunt. Its back is the only part worth hitting, so the fight is about getting up there.",
        entries: &[
            e(
                "H",
                "Dev mode only (the front screen's Hunts has every creature). Hunt the Ridgeback, or go back to fighting each other. Restarts the match either way.",
            ),
            e(
                "Shift+H",
                "Hunt the next creature there is, in its own arena: the Ridgeback and the ten after it, round and back. The dev species (gnats, sentinel) are not in the cycle; --hunt reaches them by name. Online, both players go together.",
            ),
            e(
                "T",
                "Hunt the same creature again at the next temper you have earned, and round to as tuned. Beating a creature earns its trophy at that temper and offers the next one up; the list on the right shows both. Your trophies are kept on this machine (a file beside your settings, or this browser's storage), and online each player keeps their own.",
            ),
            e(
                "Land on it",
                "There is no mount button. Jump onto the tail, or drop onto its back from a platform, and you are on it.",
            ),
            e(
                "W A S D",
                "Aboard, these are relative to the surface under your feet. The creature turning turns you with it.",
            ),
            e(
                "Ctrl or C",
                "Aboard, crouch braces. It multiplies your grip, and it is the only defence up there -- there is no dodge on a back two metres wide.",
            ),
            e(
                "Space",
                "Leave, carrying whatever the creature was doing with you. The answer to the rear-and-slam, which nothing holds through.",
            ),
            e(
                "The red strip",
                "The ridge: unarmoured, and out of reach from the ground. Enough damage there puts the creature on its side.",
            ),
        ],
    },
    Section {
        title: "Jump courses",
        in_browser: true,
        blurb: "Islands of rock hanging over a long drop, nothing to fight: the movement system is the challenge. Two easy, five hard, two barely possible -- every tier a guess until somebody plays them; docs/design/courses.md has the list.",
        entries: &[
            e(
                "N",
                "Dev mode only. The next jump course, in order of difficulty: the Stair and the Causeway (easy); the Spiral round a great pillar, the Falls over an arch and down a waterfall of stones, the Slalom between pillars and through a cave mouth, the Fork with its high and low roads, and the Waterfall -- the valley's basalt cliff, climbed up one side, behind the falling water and up the other (hard); the Spire and the Gulf (barely possible); then the Reach, a proving ground of marked distances for trying each class's mechanics. The hard courses and the Gulf have big jumps for the mechanics too; the course panel says where. From anywhere else, the first. Online, both players go together.",
            ),
            e(
                "--arena stair, ?arena=stair",
                "Start in a course by name: stair, causeway, spiral, falls, slalom, fork, spire, gulf or reach. With --p1 (or ?p1=) for the class.",
            ),
            e(
                "Falling",
                "Below the islands is a long way down. Fall and you are stood back on the last checkpoint you reached, fresh, with whatever you had out taken back; the clock keeps running. Backspace starts the course again.",
            ),
            e(
                "The panel on the right",
                "Every course, the one you are in, the last checkpoint you reached, the clock from leaving the start, and how often you fell. The clock stops at the finish: the nest on the last island.",
            ),
        ],
    },
    Section {
        title: "Challenge courses",
        in_browser: true,
        blurb: "Break the targets against a clock, in the training yard. Seven for the Champion: the sword, the hammer, the spear, all three, the trial, the crossing and the finisher (the third link held). Seven for the Shadow Reaver: the cut, the blades, the shadow, mark then cut, the gauntlet, the tower and the dash jump. Six for the Elementalist: stone, fire, wind, wind through fire, the ride and the structure jump. Six for the Blood mage: the red hand, the spike, the scythe, bleed then spike, the climb and the zip. Six for the Dual mage: dark, light, the chain, both hands, the span and the jump from the chain. A target wears a face for each blow left, the big one next: each is the mouse with the asked button lit, on a vermilion round board (left click), a yellow six-cornered one (middle) or a blue star (right). A heavy ring round a face means hold the button, an arrow up on it means leaving the floor, and one hung in the air is struck from the air. A straw figure takes anything. The later blows are small faces over it, the nearest on the left; a heavy one wears one face on a barrel, and its blows left are the iron bands round it. A mending one stands on a green coil that sinks as its time to close up again runs out. The hunter's time on the screen is the one to beat.",
        entries: &[
            e(
                "--course sword, ?course=sword",
                "Start a course by name, as its class: sword, hammer, spear, together, trial, crossing or finisher; reave, tumble, shadow, mark_and_cut, gauntlet, tower or dash_jump; stone, fire, wind, wildfire, ride or structure; claw, spike, scythe, bleed_and_spike, climb or zip; dark, light, chain, both_hands, span or chain_jump. The front screen's Courses lists them all. The clock starts on your first step, jump or attack and stops on the last target.",
            ),
            e(
                "Courses, on the front screen",
                "The training yard's courses, a first version with more to come. A class a row, its courses in order, your best beside each and the hunter's. A click starts it. Esc on a course brings the same page back, with Back to the course, Again, Next, Previous, Settings and Main menu.",
            ),
            e(
                "Z",
                "Again, at once, from anywhere: back on the start mark, fresh, every target whole, the clock at nought. Backspace does the same. A second person online is a watcher whose blows do not count, and takes a turn with Z when no run is under way.",
            ),
            e("X, Shift+X", "The next course, and the one before."),
            e(
                "Best times",
                "Kept for each class and course: a file beside the settings on a desktop, the browser's own store on the page.",
            ),
        ],
    },
    Section {
        title: "Versus stages",
        in_browser: true,
        blurb: "Places built for fighting each other: four small floating stages where knocking someone off the edge wins the round, and five King of the Hill maps. docs/design/versus.md has the maps and the rules.",
        entries: &[
            e(
                "Shift+N",
                "Dev mode only (the front screen's Versus has them for everybody). The next versus stage: the Anvil, the Ziggurat, the Caldera and the Twin Isles (floating duel stages), then the Quarry, the Glacier, the Delta, the Gorge and the Henge (King of the Hill). From anywhere else, the first. Online, both players go together.",
            ),
            e(
                "--arena anvil, ?arena=anvil",
                "Start on a stage by name: anvil, ziggurat, caldera, twin_isles, quarry, glacier, delta, gorge or henge.",
            ),
            e(
                "Off the edge",
                "On a floating stage, falling off is a knockout: the round goes to whoever is still on it.",
            ),
            e(
                "King of the Hill",
                "The point in the middle opens after a few seconds. Stand on it alone to take it -- in the air over it counts, so you can jump and fight on it, but standing on a bridge over it does not -- faster with a team-mate; both sides on it and nothing moves. While your side holds it your clock runs down, and when it runs out your side wins -- unless somebody of the other side is standing on the point, which is overtime: it lasts until the last of them steps off. Both sides on the point moves the capture neither way. The knocked out stand back up at their side's start after a few seconds. Seats one and three are blue, two and four orange, and a side cannot hurt its own. The line under the bars shows both clocks and the point.",
            ),
        ],
    },
    Section {
        title: "Player two, same keyboard",
        in_browser: true,
        blurb: "For sitting next to someone. Set the training dummy to 4 first.",
        entries: &[
            e("Arrow keys", "Move."),
            e("Right Ctrl", "Jump."),
            e("; and '", "Turn left and right — player two has no mouse."),
            e(". , /", "Poke, guard, special."),
            e("L", "The class mechanic."),
            e(
                "M",
                "The third attack button — there is no scroll wheel on this half of the keyboard.",
            ),
            e("Right Shift", "Held with a direction, dodge."),
        ],
    },
    Section {
        title: "Practice",
        in_browser: true,
        blurb: "What the other fighter does while you work on something.",
        entries: &[
            e(
                "8",
                "Dummy stands still. Press 1 to use your first ability.",
            ),
            e("2", "Dummy blocks."),
            e(
                "3",
                "Dummy attacks on a cadence, so the parry window is practisable.",
            ),
            e("4", "Dummy is a second player on the keys above."),
            e(
                "5 6 7",
                "Dummy is a sparring bot -- easy, normal, hard. It sees late, aims imperfectly, and picks a new personality every time you press one. Beginner and expert are on the Versus screen.",
            ),
            e(
                "Tab",
                "Cycle your class, where classes are chosen: in the pick before a versus round, in the halls that teach them, in a room of friends, and in dev mode. Alone in any other game the class you came in with is yours to its end. In versus, every round opens with fifteen seconds to choose -- move about and try your moves, nobody can be hurt -- and the classes are locked once the round starts.",
            ),
            e(
                "Enter",
                "In the pick before a versus round: done choosing. The round starts as soon as everybody is ready, or when the fifteen seconds run out. At one keyboard it readies both seats.",
            ),
            e(
                "F8",
                "--dev only. Hide or show the class names over the health bars. In dev mode clicking a name cycles that player's class -- against a person, only your own -- and it needs a free cursor: press Esc, or open the Oven. Without --dev the name is a label and nothing is pressed.",
            ),
            e(
                "B",
                "In the valley: open or shut your bag. Click a part, then Feed to morph: a trophy grows it a generation. The bag says why when it will not eat something. Esc shuts it too. With --dev, a second window beside it lists every item in the game under a search box, and Add puts one in your bag.",
            ),
            e(
                "Backspace",
                "Reset the match. It was R, until R became an ability key. Against a person it resets both games, on the same frame.",
            ),
            e(
                "P",
                "Pause. Against a person it pauses both games, and either of you carries on.",
            ),
            e(
                "]",
                "Step one frame. Pauses if it was running. Against a person it steps both games.",
            ),
            e(
                "[",
                "Step one frame BACK, about two and a half seconds' worth. Pauses if it was running. Local play only -- a peer is not rewinding with you. While paused, the readout under the crosshair says what the frame is doing: where her feet are, how fast she is rising, and every structure's age and climb rate.",
            ),
            e(
                "G",
                "--dev only. Play the double structure jump: two structures three frames apart and a jump nine frames after the first, which is the only shape that gets a third takeoff. It is a 50 ms double tap that nobody lands by hand, so this is how you watch one -- at speed, or paused and stepped through with [ and ].",
            ),
        ],
    },
    Section {
        title: "The Novice",
        in_browser: true,
        blurb: "The Underfall as a Novice, with an expedition's wreck to salvage (docs/world/systems/cut-c.md). Bare hands, a jump and a dodge; what lies about the wagon changes what the click does.",
        entries: &[
            e(
                "--novice, ?novice",
                "Start the Underfall as the Novice. Whatever can be taken stands under a golden column of light; the line over the tiles says what it is when you are beside it. Tiles along the bottom show what each mouse button is; the line at the bottom left says which way the wagon creaks. The senior hunter lying beside you says what to do, over a dark fade along the bottom of the screen; the kit's line, your state and the place's name wait until they are done.",
            ),
            e(
                "X",
                "Take the nearest piece of the wreck in reach. A piece for a slot already full sets down what was in it, where you stand. Standing before one of the five hunters at the top of the climb, it chooses their class instead: once to ask, once more to confirm; walking away cancels.",
            ),
            e(
                "The camp at the top",
                "Where the climb comes out, a relief party waits by a small fire: a captain in a pale coat, who speaks as you come near (walk on whenever you like), and five hunters, one for each class. Walk up to one to hear their line; X, then X again, and you are that class. The Bulwark is not offered.",
            ),
            e(
                "Z",
                "Use a salve: it mends once, and only when you are missing about half of what it mends. A weapon and armour wear out with use.",
            ),
        ],
    },
    Section {
        title: "The morph",
        in_browser: true,
        blurb: "The Underfall with a little morph at your heel from the first second (docs/world/systems/morph-in-play.md). Parts lie under coloured columns of light; every part you feed it changes its body, with a ring and a column of light.",
        entries: &[
            e(
                "--morph, ?morph",
                "Start the Underfall with a young gnawer at your heel; this is on in Play. Parts stand under golden columns of light. The line at the bottom left says what the morph is, its meals, its stage and what it leans toward, and what you carry.",
            ),
            e(
                "X",
                "With --morph, take the nearest part within reach into your bag.",
            ),
            e(
                "Z",
                "With --morph, feed the morph the first part in your bag. It always eats: it pops, a ring and a column of light open round it in the colour of what it ate, and it takes on one new thing (claws, a crest, fur) that the screen names in a word or two. (With --novice too, Z is the salve; feeding is F.)",
            ),
            e(
                "--novice --morph, ?novice&morph",
                "Both at once: the Novice's kit and the wreck, and the morph at your heel and its parts at the same hulk, in one text at the bottom left (the kit, then the morph and its bag, then the keys). X takes whichever of a piece or a part is nearer, Z uses a salve, F feeds the morph. A Novice's hands send no F, so it costs nothing; the morph alone keeps Z for feeding.",
            ),
            e(
                "F",
                "With --novice --morph, feed the morph the first part in your bag.",
            ),
        ],
    },
    Section {
        title: "Looking at it",
        in_browser: true,
        blurb: "The tools for working out why something happened.",
        entries: &[
            e(
                "F1",
                "Debug overlay: hitbox and hurtbox wireframes, guard arcs, facing.",
            ),
            e(
                "F2",
                "Freeze the skeleton at rest. Tells a bad clip from a bad rig.",
            ),
            e(
                "F6",
                "A close look at a character: the camera leaves the fight and goes round a fighter -- you first, F6 again for the next, and once more back to the fight. Move the mouse to go round them, the scroll wheel to come in close (a face fills the screen) or back out, and Alt with the wheel to look higher or lower on the body. Nobody fades for the camera being close and the crosshair is hidden. Only the camera moves: the keyboard and the clicks still play, so walk or swing and watch it, or pause with P and step with [ and ] to walk round one pose.",
            ),
            e("F7", "The Oven: every tuned number in the game, live."),
            e(
                "F9",
                "The animation hub: every clip, editable while it runs.",
            ),
            e(
                "F10",
                "Dev mode on or off, mid-session: what --dev turns on, without relaunching. The overlay, and in the Esc menu the connection details for a room -- each meeting point's connection step by step, who has been heard from, the direct line -- with a Copy details button. A room that fails prints the same details to the console (the browser's, or the terminal) whether or not it is on.",
            ),
        ],
    },
    Section {
        title: "Camera and feel",
        in_browser: true,
        blurb: "Saved to ~/.config/arena/settings.conf as you change them.",
        entries: &[
            e("- and =", "Mouse sensitivity, in multiplicative notches."),
            e("F3 and F4", "Field of view, 2 degrees a step."),
            e(
                "Page Up and Page Down",
                "Volume, a tenth a step. Every sound is made from the fight's own numbers -- a blow's weight is its impact freeze, a telegraph is as long as its startup, a footfall is the floor it lands on -- and nothing is recorded (docs/design/sound.md). cargo run -p sound --example sheet renders the whole voice to WAVs and a sheet of spectrograms without the game.",
            ),
            // Camera distance was on F5 and F6 and is not a setting any more:
            // it is the framing sphere's radius, the radius decides where the
            // eye is, and the eye is where the aiming ray starts -- so two
            // players with different distances would place the same fire pillar
            // in different spots. It is tuned in the Oven under Camera. The
            // entry outlived the binding by long enough that the help was
            // offering a key nothing answered; `a_documented_function_key_does
            // _something` is what fails next time.
        ],
    },
    Section {
        title: "The Oven",
        in_browser: true,
        blurb: "F7. Three hundred tuned numbers, grouped by family and searchable.",
        entries: &[
            e(
                "search",
                "Matches labels, families and identifiers. Opens what it finds.",
            ),
            e(
                "slider / ↺",
                "Change a value live. The arrow puts one back.",
            ),
            e("Revert", "Everything back to what is committed."),
            e(
                "Bake",
                "Write crates/sim/src/tuned.rs and every creature's own tuned.rs, commit them and push on the current branch.",
            ),
            e(
                "cargo run -p sim --bin bake_tuning",
                "The same write, without launching the game.",
            ),
            e(
                "cargo run -p sim --bin bake_tuning -- --set <id>=<value>",
                "Set knobs by the identifier their line in a baked file carries, in the unit it shows, then bake: the slider from a terminal. How a new creature gets its first numbers without a window. Repeat --set for as many as you like.",
            ),
        ],
    },
    Section {
        title: "The animation hub",
        in_browser: true,
        blurb: "F9. Every clip in the game, editable while it runs. The kinematics are \
                handled; what you set is poses, when they happen, and the curve between them.",
        entries: &[
            e(
                "clip list",
                "Grouped by family. A clip nobody has authored says so, and opens anyway.",
            ),
            e(
                "timeline",
                "Drag a key to move it. Click anywhere else to scrub. The coloured lines on an attack are the last startup, the first active and the first recovery frame.",
            ),
            e(
                "add / delete / mirror key",
                "Adding takes the pose that was already on screen, so inserting a key never moves anything.",
            ),
            e(
                "copy / paste / paste mirrored",
                "A walk's second step is the first one mirrored, and so is half of everything else.",
            ),
            e(
                "hold key",
                "Freeze on the selected key, for posing. Onion draws the keys either side of it.",
            ),
            e(
                "timing out of this key",
                "The curve between this pose and the next: drag the two handles, or take a preset. Below the floor pulls back before it goes; above the ceiling carries past and returns.",
            ),
            e(
                "reach",
                "Drag the end of a limb and the joints follow. Level and toe are the two things a foot does on the floor.",
            ),
            e(
                "looseness",
                "Lag is how many frames behind the keys a part runs; ring is how far it carries past. Weight should read as follow-through, never as delay.",
            ),
            e(
                "save and bake",
                "Rewrites the recipe file in the shape a person would have written, then re-bakes in a fresh process -- which is also how you find out it compiles.",
            ),
        ],
    },
    Section {
        title: "Other binaries",
        in_browser: false,
        blurb: "",
        entries: &[
            e(
                "cargo run -p sim --bin frametable",
                "Every move's frame data, on-block and on-hit advantage, air stats. For the Dual mage, the tiers and the numbers of the hill between her bars too.",
            ),
            e(
                "cargo run --release -p sim --bin fightspace",
                "Every fight measured in the game's own units -- a reach (the movers' second-longest pointed reach) and a jump (their shortest full held jump): its size, its starts' distance from the point, how much of it is out of reach of the middle, its levels, where its structure is, and what in it moves you. With `-- --plan <arena>` it prints that place's plan from above as SVG. docs/design/fight-spaces.md.",
            ),
            e(
                "cargo run --release -p hunt --bin opening",
                "The Underfall's opening as a Novice meets it: map lists every bred kind's home by its distance from the wreck and the main way (with its mind, size and whether the ecology says it lives); density counts the kinds awake round a spot; stand keeps a bare-handed Novice still at the wreck (or --at x,z) for --wait seconds; walk takes it from the wake spot to the fall's apron along the main way (--via-wreck to call at the wreck). --no-maw leaves the Brackenmaw out, --no-relicts keeps the kinds the ecology says died out from waking, --near/--far set the wake and rest distances. docs/world/creatures/opening.md has what it found.",
            ),
            e(
                "cargo run --release -p hunt --bin bredfight",
                "The scripted hunter against one of the Underfall's bred creatures, by row of the baked table (--kind 3,8,10, the default three; --class, --novice for a Novice (bare hands) in that class's seat, --repeats, --limit). Prints how the fight ended and how long it took, the health each side lost, and what became of every move the creature began -- whether it could be answered on sight, whether the fighter was in its way, whether it landed. --m5 sets each creature's height against the five movers' jump and poke instead. docs/world/creatures/generator/fights.md has what it found.",
            ),
            e(
                "cargo run --release -p hunt --bin quarryfight",
                "The scripted hunter against the quarry's tail: the five movers, each played by a beginner, a normal player, the plan itself and one who never dodges, twenty fights a row (--class, --fights, --limit in frames). Prints a table: won, lost, unfinished in three minutes, seconds, damage taken and dealt, plates broken, and which blow did the hurting.",
            ),
            e(
                "cargo run --release -p tell -- course <class> <number> [--skill good|beginner]",
                "The game told in prose: a scripted run of a challenge course (the class's nth course, or a course's own name) replayed and narrated as a short scene, each sentence carrying its measured cause -- metres from the fighter, how far a blow's volume ended from the middle of what it struck, where and how big the target sat on the fighter's own screen (a speck under --px pixels, small under 3 % of the height), the time a move and a pause took, the freeze, the number and the sound. Each beat is one sentence in three clauses in order: the verbs as a story (each stretch of the run set beside the quickest verb on the class's sheet, and which beat of its verb's development it is), the picture (what is under and around her, and the target's place and size on the screen, and how long it was in clear view before the press) and the world (what the place forces, what answered). The default is short, and its last line counts its tokens; --detail tells every blow, every figure and the sheet's own lines. --no-space, --no-screen, --no-time, --no-world turn a reader off; --no-development, --no-safety, --no-plan, --no-help turn off the verb's development beat, how long she could stand still, what was on screen before the press, and what the game did for her (the jump and wall-jump buffers and ledge catches); --run-by script|bot|first-attempt says whose run it is (a tape from hunt::course is a script, any other unknown); --seat N whose camera (from 1); --screen-size WxH (1280x760); --save FILE keeps the tape. docs/design/exploration/0047_the_game_told_in_prose.md.",
            ),
            e(
                "cargo run --release -p tell -- journey <class> [--solo] [--bank] [--skip-lesson] [--save FILE]",
                "Walk from the wreck through graduation, defeat, retry and the first notch. Use --solo to leave the companion behind, --bank to watch the upheaval or --skip-lesson to go straight to the hunt. The saved route replays from the same wake.",
            ),
            e(
                "cargo run --release -p tell -- first-hour",
                "Stage the summit-to-first-quarry live observer: verify the accepted class choice, Harrowgate travel, and a control walk to the quarry's warning. It starts at the summit hunter and does not cover the climb or camp approach. docs/context/first-hour.md.",
            ),
            e(
                "cargo run --release -p tell -- run <tape-file>",
                "Narrate a saved replay the same way (the flags of `tell course`).",
            ),
            e(
                "cargo run --release -p tell -- walk underfall | walk --tape FILE [--save FILE]",
                "A walk told as a scene (the moments between action; `course` and `run` are blow-centred and say little of a walk with no blows). `walk underfall` records the testers' bot walking the Recruit from the wake ledge to the great waterfall's foot (about 1:36, a quarter of a minute to record); `--tape` narrates one already recorded. The unit is the stretch of travel, a beat is a new thing, and a beat is two lines on four layers: the picture (what is in view and how far, its height on the screen as a share and in pixels, grown or shrunk since the last beat; `--no-screen`), what turned toward her (a creature that came to face her, came on at so many m/s, lifted its head or ran, with kind, distance and bearing; `--no-world`), what the route promises (the next landmark and what the straight line to it crosses, climb, descent, water; `--no-space`) and the clock (seconds since anything new, her pace against her free pace, slowed by water or slope or by neither; `--no-time`). A stretch over 10 s with nothing new is told as a long empty stretch. The last lines have the numbers with no pass marks: new things and a minute, the longest stretch with nothing new, how many creatures turned toward her, when the great waterfall was first in view and what share of the walk it was on the screen, and the tokens. --detail adds the second and third creatures in view and more of each list. docs/design/exploration/0047_the_game_told_in_prose.md.",
            ),
            e(
                "cargo run --release -p tell -- why <class|course> [n] [--skill good|beginner] [--limit FRAMES] [--shift FRAMES --press jump|left|right|middle|mechanic|dodge] | --tape FILE",
                "Why a course run failed, in one sentence, and the one change that would have fixed it. A failed run is one the course sent back to a checkpoint (a fall, the wrong target, a section's clock) or that ended unfinished. The cause is read from the simulation: too early, too late, too short (the ledge's gap read through the terrain), wrong direction (aim against the target's bearing) or ran out of time (the seconds lost, against the verb sheet). The fix is a counterfactual: the failing attempt is replayed from its checkpoint with one press moved up to 30 frames, held up to 24 longer, or the aim turned, and the smallest change that gets past the failure is told, with the window of shifts that work, the seconds repeated and how much of it was easy ground. --shift makes a handmade failure by moving every press of a button. The narrator ends a failed course run with the same lines. No pass marks.",
            ),
            e(
                "cargo run --release -p tell -- fair <class|course> [--skill good|beginner] | fair --all-mechanic",
                "Fair and punishing as numbers, for the six mechanic courses (Champion crossing, Dual mage span and chain_jump, Blood mage zip, Shadow Reaver dash_jump, Elementalist structure), one row per course and source (the good run, handmade jump-shifted tapes of it, the beginner run): the failures, how many have a cause and a fix named by `tell why`, the redo seconds per failure (mean, median, worst), the longest wait to the next attempt, and the narrowest timing window found in frames. No pass marks. What it cannot measure: docs/world/ops/fair-and-punishing-2026-12-28.md.",
            ),
            e(
                "cargo run --release -p tell -- sheet --out FILE",
                "The owner's rating sheet: ten stretches of narration (five course runs, three cuts of the Underfall walk, two stand-ins for First-hunt openings, which `tell` cannot narrate yet), each under 300 words and cut at a beat boundary, each followed by `How did this feel (1 to 5): _` and `Why, in a few words: _`, and a block marked FOR THE RIG with the narrator's known answers. The owner's numbers are set beside the readers'. Nothing is reworded for the sheet. The generated one: docs/world/ops/owner-rating-sheet-2026-12-28.md.",
            ),
            e(
                "cargo run --release -p tell -- verbs <class>",
                "The verb sheet of a class: about a dozen verbs (a move, or a chain the owner names), each measured by running the real simulation on open flat ground -- metres flat, height, seconds to settle and to act, what it leaves her in and spends, which verbs can follow. A Dual mage's Q and E and a Blood mage's E are not on it: they need a full bar or a full heart meter first.",
            ),
            e(
                "cargo run --release -p tell -- body <cast-name|seed>",
                "A creature's plan read back as proportions: one dominant real animal of five and the departures from it (a finding when it needs three), the build ratios read off the skeleton, what the body promises (charge, dig, sprint, bear weight) and whether its moves keep it. Takes a cast species by name (Ridgeback) or a fresh seed (33:5).",
            ),
            e(
                "cargo run -p tell -- reader-prompt <intent.txt> <narration.txt> [--profile heavy|fluid|kind|exact] [--checklist FILE]",
                "Print the exact prompt for the reader: a cheap model given only the intended feel and the narration, asked where they differ and at which beat the scene goes slack. --profile puts one of the four target feels first, with every feel word read under it (the vocabulary is crates/tell/data/feel.txt, a hypothesis to correct against the owner's ratings). rig/reader-prompt.md says how to run it.",
            ),
            e(
                "cargo run --release -p tell -- spotcheck prepare <class> <number> | <course-slug> | --tape FILE --out DIR",
                "Prepare the spot check: narrate a run and write DIR/narration.txt, DIR/prompt.txt (only the narration and the questions: what three fresh cheap readers are given) and DIR/questions.json (each question's known answer, read from the simulation, or marked split where reasonable readers differ). rig/spotcheck.md says how to run the readers.",
            ),
            e(
                "cargo run --release -p tell -- spotcheck prepare-pair <class:n | slug> <class:n | slug> --out DIR",
                "Prepare the spot check for two courses in one prompt (about half the cost of a reader call per course): DIR/prompt.txt holds ACCOUNT A and ACCOUNT B with their lines numbered, and both sets of questions labelled A1.. and B1..; DIR/questions.json the same labels. Each split question also asks the reader for `cites: <line numbers>`, which `spotcheck score DIR a.txt b.txt c.txt` prints per reader with whether they overlap, and scores per course and in total. The one command and the three reader calls are in rig/spotcheck.md, THE ONE MEASUREMENT.",
            ),
            e(
                "cargo run -p tell -- spotcheck score <dir> <a.txt> <b.txt> <c.txt> [--min-agreement F] [--min-correct F]",
                "Score three readers' replies: per question the three answers, whether they agree and are right; totals for agreement and correctness, split questions apart, and the tokens the narration and prompt cost. Exits 1 below a threshold flag (a fraction from 0 to 1).",
            ),
            e(
                "cargo run -p tell -- reader-prompt --compare <a.txt> <b.txt> [--kind moment|course|fight|attack|body|between] [--profile name]",
                "Print the prompt that ranks two narrations of one kind: the reader answers each line of the section D checklist (crates/tell/data/checklists.txt) with yes, partly, no or the narration does not say, then says which narration is ahead on which lines and which two or three lines separate them most, and whether each scene is engaging or lackluster and at which beat it goes slack. No total and no score. With --intent FILE in place of the second narration, one narration is judged against the intent.",
            ),
            e(
                "cargo run --release -p hunt --bin waterfight",
                "Fights in the Underfall's water against the same fights on dry ground: the three bred kinds that swim, the one that walks and the Brackenmaw, for every mover and a Novice, on dry ground, in the shallows and over a head, under four settings of the water knobs (--seeds, default 3; --rows for each creature and class). --shipped touches no knob and gives dry against over a head, a row a fighter. --edge puts the Brackenmaw at the edge of the deep and holds each fighter out over it, beside the same stand on dry ground; --trace <class> (--ground dry or deep, --seed) plays one Brackenmaw fight and writes a line a frame to the file $WF_TRACE names. docs/world/water-bodies/fighting-in-water.md has what it found.",
            ),
            e(
                "cargo run -p sim --bin goad",
                "The Dual mage's two bars, driven by named input scripts -- alternate, one-sided, finisher, idle, ascend -- in an empty arena and against a dummy. Prints when each tier is reached, when the band is left, how long the lower bar lasts outside it, what the burn cost, and whether she ascended. Name one script for it frame by frame.",
            ),
            e(
                "cargo run -p sim --bin weight",
                "The Bulwark's shield weight, driven by named scripts -- openers, load, decay, pushback, stomp, slam, wall. What each class's opener deposits blocked and parried, a sword string loading it, a full shield draining on its clock, the shove at five weights, and each creature move into a raised guard. Name scripts to run only those.",
            ),
            e(
                "cargo run -p sim --bin tally",
                "The Shadow Reaver's v2, driven by named scripts -- range, stall, pattern, greedy, stick. Prints how many of the shadow's copies land at range with and without its self-aim, how a full tally fades, what the whole send-mark-cross-cash pattern deals and how long it takes, and what melee with the shadow at her heel is worth. Name one script for it frame by frame.",
            ),
            e(
                "cargo run -p anim --bin bake",
                "Re-bake the animation clips from their recipes.",
            ),
            e(
                "cargo run -p anim --bin bake_beast",
                "Re-bake every creature's pose table from its recipes in crates/anim/src/beast/<species>/, each into its own crates/sim/src/species/<species>/baked.rs. Its parts are simulation geometry, so this one writes into crates/sim. --species <name> for just one.",
            ),
            e(
                "cargo run -p anim --bin export_beast -- <species>",
                "Write a creature's skeleton and part boxes at rest, as the game's rig places them, to target/art/<species>.json: what a body formed by hand is sculpted over (art/<species>/build.py, art/blender.sh to run it). docs/design/exploration/0030_a_target_body.md.",
            ),
            e(
                "cargo run -p anim --bin preview_beast -- <clip>",
                "Draw a creature as a contact sheet PNG, into target/beast-preview: the creature from the side, from above, and every frame overlaid. --all for every clip, --states for the poses the simulation produces rather than the baked ones, --species <name> for a creature other than the Ridgeback. Green is a surface you can stand on, red is a weak point, and the dashed line is how high a full hop reaches.",
            ),
            e(
                "cargo run -p sim --bin essence",
                "What the Blood mage measures: the pool each move leaves and how long it lives, what each move drinks when it lands over a pool, and the grey bar over a scripted exchange. The first thing to run after touching the class.",
            ),
            e(
                "cargo run -p sim --bin elemental",
                "What the Elementalist's v2 measures: what a hold of Q or E is worth and costs in ground, how high the Updraft lifts each class, what the two rings do at each distance, what fire does to an air shot, where Quake and Tremor put their stone, and what a dodge into a stone leaves. Six scripts, each also runnable alone: charge, lift, ring, spray, quake, break.",
            ),
            e(
                "cargo run -p sim --bin beastcheck",
                "What a creature measures: how high every surface you can stand on is, standing and in each state that lowers one, against how high a fighter can actually jump. The climb is a geometry problem, and this is the geometry. --species <name> for a creature other than the Ridgeback; everything it prints is read off the species' table.",
            ),
            e(
                "cargo run -p sim --bin breedcheck",
                "What the creature builder makes of the cast: every creature rebuilt from its genome beside its hand-written table (legs, hips, length, span, every move with its frames and damage, what it drops), and the verdict on each. `feathers <seed>` watches a Ridgeback given a Galewing's feathers generation by generation, `mantis <seed>` one given a Mantis's claw, `drift <seed>` every creature forty generations alone, `herd <seed>` the biggest Ridgebacks bred to each other. `moves [name]` measures every move against the bestiary contract (its tell, how much and how early the silhouette moves, the lane and range its hit reaches, its answer, and the kit's totals: unanswerable, safe, lookalike windups, ranges covered); `gaits` lists every creature's gaits by speed. `film` and `strides` take a creature by name, or `<name>+spades` for it standing on a digger's forelimbs (a burrower).",
            ),
            e(
                "python3 scripts/breed-motion.py [--gaits] <outdir> <name>...",
                "Draw how crossbred creatures move: moves_<name>.png is every move from rest through its tell, the strike (red spheres: what it hits; orange rings: where it will land) and the held punish window to recovered; with --gaits, gaits_<name>.png is every gait's cycle with its footfall diagram. Runs `breedcheck -- film` and `-- strides` itself. Needs Pillow.",
            ),
            e(
                "python3 scripts/breed-sheet.py <dir>",
                "Draw the sheets in docs/design/gallery/breed/ from `breedcheck -- boxes` dumps in <dir>/lines/: one row per lineage, the generations across, each body isometric on a gridded ground, a red frame where a major moved. Needs Pillow.",
            ),
            e(
                "cargo run --release -p sim --bin generate",
                "The creature generator: searches genomes for each place (a place is a few numbers -- light, water, cover, height, food, footing, magic) over a grid of size, diet and how it fights, scores each on fitting the place, plausibility and how it reads, keeps a varied dozen, and bakes them to crates/sim/src/breed/bred.rs. The same seed gives the same file; `--dry` prints without writing, `--rounds N` searches less. docs/world/creatures/generator/first-proof.md.",
            ),
            e(
                "cargo run --release -p sim --bin ecology",
                "The creature generator's ecology run: for each place, who eats whom (a web derived from the genes by rules with reasons: size, medium, reach, senses against hiding, armour, and the place's own food), how many of each kind there are once many seasons of births, hunting and starving have settled, which kinds die out and why, the mutants (crossed and mutated survivors that still pass the generator's gates) that take their place, and where each surviving kind dens and feeds on the real ground. Writes crates/sim/src/breed/ecology_baked.rs, which `homes` reads in place of the lattice, and the data and tables in docs/world/creatures/generator/ecology/. --dry runs and prints without writing. tests/ecology.rs fails if the committed table is not what it writes (the full check is #[ignore]d: it runs both places, about ten seconds in release). The report is docs/world/creatures/generator/ecology.md.",
            ),
            e(
                "python3 scripts/ecology-sheet.py [datadir]",
                "Draw the ecology run's pictures from its data (docs/world/creatures/generator/ecology/): for each place a food web (a node a kind, an arrow from eater to eaten, grey where it died out) and a top-down map with each kind's den and feeding ground. Needs Pillow.",
            ),
            e(
                "python3 scripts/bred-sheet.py <dumps> <outdir>",
                "Draw the generator's contact sheets (docs/world/creatures/generator/sheets/) from `breedcheck bred underfall` and `breedcheck bred wood` dumps in <dumps>: one cell per baked creature with its grid cell, score and description, isometric box bodies at rest. Needs Pillow.",
            ),
            e(
                "python3 scripts/bred-before-after.py . <before> <after> <rows> <out.png> [flat|at|at-flat|area]",
                "Draw kinds of the baked table before and after a change to the builder, from two `breedcheck bred all` dumps: the side and the two three-quarter views of the boxes a blow is tested against. `flat` draws them black, `at` at the size they have on a screen at 15 m, `area` prints the area there is to hit. Needs Pillow and numpy.",
            ),
            e(
                "python3 scripts/bred-silhouettes.py <dumps> <outdir> [prefix]",
                "Draw one sheet a place of every baked creature's side silhouette, small, in a grid (docs/world/creatures/generator/sheets/silhouettes_underfall.png and silhouettes_wood.png; the optional prefix, `before_`, names the sheet of an earlier table): flat ink so only the outline reads, the plates a vocabulary round added (a sail, a frill) in teal, a letter under each for the new genes it carries (N long neck, L lean, S sail, F frill). Reads the same `breedcheck bred` dumps as bred-sheet.py. Needs Pillow.",
            ),
            e(
                "python3 scripts/magic-sheet.py <dumps> <outdir>",
                "Draw the creature-magic sheet (docs/world/creatures/magic/sheet.png) from a `breedcheck bred underfall` dump in <dumps>: a row a school (stone, fire, air, light, dark, blood, shadow, shape), its colour down the left, and the look the design's choosing rule picks drawn on three real bodies (a four-legged walker, a long-necked browser, a many-legged trunk) as grey side-view boxes, with the fall to the next look where a body lacks the part, and a column of the school's other looks. Reuses bred-silhouettes.py's parse. Needs Pillow.",
            ),
            e(
                "python3 scripts/magic-places.py <dumps> <outdir>",
                "Draw one magic sheet a place (docs/world/creatures/magic/sheet_underfall.png and sheet_wood.png) from the `breedcheck bred underfall` and `breedcheck bred wood` dumps in <dumps>: every kind of the baked table that has a school, its built body in side view with the indicator parts its genes chose (the real `look.*` parts of the body) in its school's colour, grouped by school -- the place's own, then its neighbours, then the rare -- under the place's dominant, neighbour and rare shares counted off the table. Reuses bred-silhouettes.py's parse. Needs Pillow.",
            ),
            e(
                "python3 scripts/sleeper/pose.py [out.png]",
                "Draw the Sleeper -- the beast asleep in the mountains east of the High Plane -- standing and asleep, from six sides (scripts/sleeper/beast.py builds it: a skeleton with flesh, plates, horns and a club on it, meshed from a distance field). python3 scripts/sleeper/terrain.py lays the sleeping beast on the map: it writes crates/sim/src/valley/sleeper.bin, how far it raises the land, and sleeper_arch.txt, its horns as stone arches. cargo run --release -p look --example sleeper, then python3 scripts/sleeper/sheet.py, draws the beast, the shape made of it and the mountain with it in, side by side; python3 scripts/sleeper/vista.py draws the land with it from where a player stands -- the High Plane's edge, the Pinewood road, the Saddle -- in seconds. Needs numpy, Pillow, scipy and scikit-image (docs/design/valley.md, the Sleeper).",
            ),
            e(
                "cargo run -p sim --bin critcheck",
                "Can every move touch something short? Stands one critter of a pack at 1, 2, 3 and 5 m in front of each class, crosshair on its middle, presses every move, and prints where it touched -- beside where the same move touches a fighter standing there, which is what it is held to. The dev pack's 0.6 m gnat by default; --species <pack> --kind <name> for another.",
            ),
            e(
                "cargo run -p anim --bin preview -- <clip>",
                "Draw a clip as a contact sheet PNG, into target/anim-preview. Add --feet for a per-frame table of what each foot is doing, or --all for everything.",
            ),
            e(
                "cargo run -p anim --bin audit",
                "Does the animation match the hit volume? Throws every attack of a class (--class <name>; the Champion by default, or name a clip), draws the volume the hit test has out on each frame over the clip's contact sheet in target/anim-audit, and prints how far each hand is off the volume's axis, how far the line through the hands is turned from it, and the worst per move.",
            ),
            e(
                "cargo run -p anim --bin export -- docs/preview/anim.json",
                "Write the skeletons and every baked frame out as JSON, for the browser bench in docs/preview.",
            ),
            e(
                "cargo run -p hunt --bin fight",
                "Play a scripted hunt and report on it: how much of what the creature throws can be answered on sight, how long the openings are, how varied its moves are, and how long anyone stays on its back.",
            ),
            e(
                "cargo run -p hunt --bin fight -- --class <name> --repeats <n> --trace --seed <n> --hunters <1|2> --frames <n> --species <name> --temper <n> --gamble --hand --novice <gear>",
                "The same, with a different class, several seeds, the play sequence printed move by move, or another creature (any with a hunter plan in crates/hunt/src/plans/), at a temper (0 to 3). Every class is played as itself (crates/hunt/src/class.rs), and THE CLASS -- or, with --repeats, the last line -- counts what it did: shadows sent and lotuses, pillars and shots, spikes and blinks, the Dual mage's hands and goads, the Bulwark's guards. --gamble plays the creature's second plan, the one that takes a risk the first will not (the Mireback's: let the tongue land once the toad is low, to be swallowed and hit the stomach), where it has one. --hand holds the hunters to what a person's hands could send. --novice puts the first hunter in a Novice's kit, bare-handed or in the gear named (spear, maul, jerkin, mail, comma separated). Against the Mantis, MANTIS_PLAN=repeater, jumper or dodger plays one of the duellist's three ablations, MANTIS_HABIT=off turns its habit memory off for the run, and MANTIS_DEBUG=1 prints the hunt frame by frame. Against the Siegeshell, --hunters 2 is the pair it is tuned for: one on the legs and one climbing for the crown, the call between them read off where the climber stands; SIEGE_DEBUG=1 prints the hunt frame by frame.",
            ),
            e(
                "cargo run -p sound --example sheet",
                "Every sound the game makes, on one sheet, without starting it: a WAV per cell in target/sound-sheet/ and one picture of spectrograms -- blows by weight, by edge, by what was struck and how big it was; footfalls by floor; telegraphs by startup; growls by the animal; the parry, stone, fire, blood and wind. Listen, look, change a number in crates/sound/src/patch.rs, run it again: the same loop the skies have.",
            ),
            e(
                "cargo run -p hunt --bin replay -- <file> --trace",
                "Judge a fight somebody played. The file is a replay the game saved (Y, the Esc menu, or --record). It is put back through the simulation, checked against the frame and checksum the game ended on, and judged by the creature's report -- the one fight prints for the scripted hunter -- with a table of what each fighter threw, landed, dodged and took beside it; a versus replay gets the rounds and the two tables. --trace adds the play sequence. Exits non-zero if this build does not reproduce the fight (a different build or tuning: the file names both).",
            ),
            e(
                "cargo run -p hunt --bin brood -- --class <name> --all --repeats <n> --seed <n> --hunters <1|2> --balanced --quiet",
                "The Broodmother's three plans side by side -- balanced, brood only, mother only -- with her own lines: time and damage on the brood, the sacs and her; sacs popped, burst and held; pops per slam window; guarded bites; rooted time; strand trips; clutches. The balanced plan has to beat both.",
            ),
            e(
                "cargo run -p net --bin soak",
                "Headless rollback soak: thousands of frames, checked for divergence.",
            ),
            e(
                "cargo run -p net --bin p2p_localhost",
                "Two real peers over UDP on localhost, checked for desync.",
            ),
        ],
    },
    Section {
        title: "Scripts",
        in_browser: false,
        blurb: "",
        entries: &[
            e(
                "./scripts/screenshot.sh [out.png] [seconds]",
                "Render headlessly with Xvfb. No GPU needed.",
            ),
            e(
                "./scripts/places.sh <prefix> '<x,z[,y][@yaw,pitch];...>' [game arguments]",
                "Pictures of several places in one start of the game (SHOT_PLACES), to look at: <prefix>_place1.png, _place2.png, ... A picture after the first is drawn after the ones before it, so a hand-over picture is taken from a start of its own.",
            ),
            e(
                "./scripts/cargo.sh <cargo args>",
                "Cargo, starting warm in a worktree and keeping time in target/build-times.log, with a BUILD ALERT for a build over ten minutes. --report totals today's.",
            ),
            e(
                "./scripts/seed-target.sh",
                "Give a git worktree the main checkout's compiled dependencies, or with --give the main checkout this worktree's. cargo.sh runs both.",
            ),
            e(
                "./scripts/warm.sh",
                "Compile, once and in the background, every outside library a gate, a picture or the play tool needs: what a new container does first. --state says how far it is; --wait waits for one already running.",
            ),
            e(
                "./scripts/one-build.sh",
                "Check that the tests ask for the same outside libraries as the game does, so none is compiled twice. The gate runs it.",
            ),
            e(
                "./scripts/clean-targets.sh",
                "List the build output that can go when the disk is low: idle worktrees' targets, incremental caches, old kept games. --go deletes them. CLEAN_IDLE_HOURS says how long is idle (24).",
            ),
            e(
                "./scripts/game-bin.sh",
                "Print a game built from exactly this source, building one only if no checkout has yet. The screenshot, reel and profile scripts use it.",
            ),
            e(
                "./scripts/bowl-capture.sh <game> <new-directory> [from to step width]",
                "Film the recorded attack with its camera track. Set TAKE=column for the march. Supply a native game binary and a working display. The script checks the frames and writes contact.jpg and take.mp4.",
            ),
            e(
                "python3 scripts/bowl-resume.py <game> <directory> <column|bowl> [--width W] [--step N]",
                "Capture the march or attack in chunks on a working display. Repeat the same command with the same game build and recording to resume after an interruption. The finished film is take.mp4.",
            ),
            e(
                "./scripts/reel.sh <name> <display> <frames> <interval> [VAR=value ...] -- [game args]",
                "Film the game headlessly: a run of pictures a set interval apart, then a GIF and a contact sheet, in target/reel. How a character's look is judged -- a portrait, a turntable, a walk; docs/design/cast-look.md has the commands.",
            ),
            e(
                "python3 scripts/check-wake.py <frames> [--render target/release/game]",
                "Check that the buried quarry moves the soil. With --render, record the fixed overhead view of the 34 metre hunt in a new directory. Otherwise read its raw PNGs. Requires Pillow. Review the later strikes separately.",
            ),
            e(
                "python3 scripts/contact-sheet.py <input.gif|video> <out.png> [--frames START:END] [--every N] [--columns N] [--width PX]",
                "Make a timestamped chronological sheet from an existing GIF or video. Frame ranges are zero-based and end-exclusive; --every samples within the range. GIF timestamps use cumulative encoded delays, while videos use ffprobe presentation timestamps and ffmpeg for selected, resized frames. docs/context/operations.md.",
            ),
            e(
                "./scripts/p2p-localhost.sh",
                "Two game windows playing each other locally.",
            ),
            e(
                "./crates/web/build-sandbox.sh",
                "A self-contained browser frame-data tool.",
            ),
            e(
                "./crates/web/build-game.sh",
                "The whole game as a web page, ready to publish.",
            ),
            e(
                "./scripts/web-smoke.sh [out.png]",
                "Load the built web page in headless Chromium: fails on any console error, failed request or missing controls entry, and leaves a screenshot. Then two tabs open one sealed room and must meet as players one and two.",
            ),
            e(
                "node crates/web/front-mem.mjs URL [rounds]",
                "The front-menu smoke's path (story, hunt, versus, valley, each left to the main menu) with the browser's resident memory and the page's JavaScript heap printed after each way in and out; `SHOTS=1` takes the smoke's pictures too. Run against a page `web-smoke.sh` built (`python3 -m http.server --directory target/web 8080`).",
            ),
            e(
                "./scripts/room-desktop.sh [prefix]",
                "A page opens a sealed room and the desktop build joins it with --join, through mosquitto on this machine, under Xvfb: they must meet as players one and two and play without a desync. Leaves a screenshot of each and the desktop's log.",
            ),
            e(
                "./scripts/gate.sh",
                "Everything a change passes before it is offered or merged, once each: format, every test, lint, the browser build's type-check, and the frame budgets alone at the end; a compiler or lint warning fails it. One PASS or FAIL line, and what each step took.",
            ),
            e(
                "python3 scripts/check-context.py",
                "Checks the context index, docs/context: every link and every path it names leads somewhere, no page is orphaned or over length. The gate runs it; one PASS or FAIL line.",
            ),
            e(
                "./scripts/test-all.py [-p crate ...] [--only name,name] [--timed]",
                "The whole test suite, as many test programs at once as there are cores, the longest first. Says the slowest programs; a program's output is printed only if it fails.",
            ),
            e(
                "./scripts/versus-check.sh",
                "Build versus and run exactly the tests that pin it bit for bit: class kits, combat, versus stages, determinism, the budgets and the sizes. One PASS or FAIL line; the first thing run on every merge of world work.",
            ),
            e(
                "./scripts/setup-tools.sh web|shot|browser|all",
                "Install, once, the tools a fresh machine lacks: wasm-bindgen for the web build, Xvfb and a software GPU for screenshots, Playwright for the smoke test. The one place those steps are written; start it in the background.",
            ),
            e(
                "./scripts/bake-bred.sh [rows|all]",
                "Grow the Underfall's bred creatures' bodies and write them to crates/game/assets/bred/, a file a kind: the kinds the game ships, or the rows named, or all. Run it when a test says a kind was bred again. It sets BAKE_BRED, which the baking test reads.",
            ),
            e(
                "./scripts/stand-line-up.sh out.jpg BODY...",
                "A dev tool for judging the creature generator: stands bodies (U<row>, <seed>:<index>, F<..>) on open ground in daylight, side-on, a fighter beside each, and tiles the pictures into one numbered sheet. A body not yet baked is drawn as boxes; set BAKE_STAND (a comma list of picks, with BAKE_STAND_LEN for the length in metres) to bake the grown skin of a stood body first.",
            ),
            e(
                "python3 scripts/bred-truescale.py",
                "One sheet of side silhouettes of the generator's bodies at true scale with a 1.8 m person in every cell, read from `breedcheck truescale`. A dev tool for judging size.",
            ),
            e(
                "scripts\\play-windows.cmd [args]",
                "Windows, from nothing: double-click it. Installs the C++ build tools, Git and Rust if missing, clones the game into %USERPROFILE%\\video-game (or pulls the latest), then hands over to the launcher in that version, which plays it in release mode, passing on its arguments. Inside a checkout it plays that checkout and leaves git alone.",
            ),
            e(
                "scripts/play-macos.command [args]",
                "macOS, from nothing: double-click it. Installs Apple's Command Line Tools and Rust if missing, clones the game into ~/video-game (or pulls the latest), then hands over to the launcher in that version, which plays it in release mode, passing on its arguments. Inside a checkout it plays that checkout and leaves git alone.",
            ),
            e(
                "./scripts/play.sh [--shots <dir>] [--log FILE] [command]",
                "The game from a shell, as text: one process holds a world and answers short command lines (start, obs, eye, step, raw, do, watch, save). Builds the release binary if it is missing. docs/world/playbook/tools/play.md.",
            ),
            e("./scripts/dev.sh", "The game in full development mode."),
            e("./scripts/help.sh", "This text."),
        ],
    },
    Section {
        title: "Environment variables",
        in_browser: false,
        blurb: "Mostly for headless capture and for scripting comparisons.",
        entries: &[
            e(
                "DEMO=1",
                "Drive player one from a script instead of the keyboard.",
            ),
            e("DEBUG_OVERLAY=1", "Start with the F1 overlay on."),
            e(
                "ARENA_CHECKOUT=<dir>",
                "Read the models from, and bake into, this checkout rather than the one the program was built in. scripts/game-bin.sh sets it.",
            ),
            e(
                "SHOT_FRAME=<n>",
                "Run to exactly frame n and stop. Makes two captures comparable.",
            ),
            e(
                "SHOT_IDLE=<path>",
                "Save a picture on the first frame on which the scene round the camera has finished being built, then stop: the picture a player sees once the opening has lifted, whatever the machine's speed. SHOT_FRAME counts simulation frames and says nothing about how much of the scene is drawn yet.",
            ),
            e(
                "SHOT_IDLE_EXTRA=<n>",
                "With SHOT_IDLE, wait n more drawn frames after the scene is built (8 if not given), for the last pipelines to compile.",
            ),
            e(
                "SHOT_OPEN=<path>",
                "Save a picture of the first frame a player is shown after the opening's cover lifts, then stop.",
            ),
            e(
                "SHOT_RENDER=<a>,<b>,...",
                "Save a picture at each of those drawn frames, counted from launch, to see the scene being built. Names come from SHOT_OUT.",
            ),
            e(
                "SHOT_PLACES=<x,z[,y][@yaw,pitch];...>",
                "Stand player one on each place in turn, as SHOT_AT does (@yaw,pitch in radians turns the look there), wait SHOT_PLACE_FRAMES drawn frames, save <SHOT_OUT>_place1.png, _place2.png, ..., then stop. Use DEMO=0. Pictures after the first are not a fresh start's. See scripts/places.sh.",
            ),
            e(
                "SHOT_PLACE_FRAMES=<n>",
                "With SHOT_PLACES, the drawn frames to wait on each place before the picture (40 if not given).",
            ),
            e(
                "SHOT_OUT=<prefix>",
                "With SHOT_RENDER, where the pictures go: <prefix>_0001.png and so on (target/shot if not given).",
            ),
            e(
                "SHOT_BASE=1",
                "Take the picture as the game was before the slope work of 2026-12-12: the softer stop near the climb limit, the one limit in every direction and the camera's rise on a slope are all switched off, for a before picture from the same build. A capture hook only, as SHOT_AT is.",
            ),
            e(
                "SHOT_SHARE=<s>",
                "How much of the eye's distance the camera may rise by on a slope (0.15 is the game's own), for pictures of one value against another. A capture hook only.",
            ),
            e(
                "SHOT_ALPHA=<a>",
                "With SHOT_FRAME, draw the stopped frame a (0 to 1) of the way on from the one before it, the way a picture between two frames is drawn in play. Without it the share is wherever the clock stopped, usually 0.",
            ),
            e(
                "SHOT_FILM=<from>,<to>,<step>",
                "Stop on every step'th simulation frame from from to to in turn, hold each a few pictures with its number as the window's title and in the log, then go on, and exit after the last: whoever films reads the title and grabs the screen. A capture hook only, as SHOT_SLOW is.",
            ),
            e(
                "SHOT_PATH=<file>",
                "Walk player one along a path already walked, a line a simulation frame: x y z yaw pitch, the feet in map metres and the look in radians, laid over each frame after it is run. With SHOT_FILM it films a climb the simulation made elsewhere. A capture hook only, as SHOT_AT is.",
            ),
            e(
                "SHOT_TRACK=<path>",
                "Read a camera track with one row per simulation tick, starting at tick zero. Each row contains six space-separated numbers giving the eye x y z and the target x y z. Use distinct points and finite coordinates.",
            ),
            e(
                "SHOT_REC=<from>,<to>,<step>",
                "Film at the game's own pace however slowly it draws: each picture is step sixtieths of a second on from the last, and every step'th simulation frame from from to to is saved as SHOT_OUT_<frame>.png, then the run exits. A capture hook only, as SHOT_SLOW is.",
            ),
            e(
                "SHOT_DUEL=<level>",
                "Have the sparring bot play player one as well, at that level, with the camera turning where it looks, from frame SHOT_DUEL_FROM on (from the start without it), when SHOT_PRESS2 lets go of player two as well: two bots filmed from player one's own camera. A capture hook only, as SHOT_AT is.",
            ),
            e(
                "SHOT_SLOW=<n>[,<from>]",
                "Run one frame every n pictures, each picture a 1/n share further between frames, from frame from on (from the start without it). A slow renderer then still draws every moment between frames, and what the renderer remembers between pictures, like the arc behind the Champion's blade, comes out as it would on a fast machine.",
            ),
            e(
                "SHOT_SWING=uv|alpha",
                "Draw the arc of the Champion's cut solid: uv paints how recently the blade was there in red and which edge it is near in green; alpha paints how opaque the shader made it. For seeing where the arc is and why it looks the way it does.",
            ),
            e(
                "SHOT_BARS=<dark>,<light>",
                "Start a Dual mage with her two bars there, so a capture can look at the wings without playing up to them. Ignored for any other class.",
            ),
            e(
                "SHOT_WEIGHT=<n>",
                "Start every Bulwark's shield holding n weight, so a capture can look at a loaded shield without blocking up to it. It drains, so pair it with an early SHOT_FRAME.",
            ),
            e(
                "SHOT_CHASE=1",
                "With --range <name>, start a chase far from home: player one carries the range's egg out on the road nearest it, and its creatures are out of their range after them. Pair it with DEMO=0, an early SHOT_FRAME, and SHOT_YAW to look back at them.",
            ),
            e(
                "SHOT_MOMENTUM=<n>",
                "Start every Champion with n momentum, so a capture can look at the meter and the glow on his weapon without landing his way up to them. It holds two seconds and then drains, so pair it with an early SHOT_FRAME.",
            ),
            e(
                "SHOT_FORM=<weapon>,<n>",
                "Start every Champion with her liquid weapon in that shape (sword, hammer or spear), as it is n frames after the move that called it ended: SHOT_FORM=hammer,0 is a whole hammer, and SHOT_FORM=spear,130 with SHOT_FRAME=90 is a spear halfway through melting back into the coil round her arm. The clock runs on, so pair it with SHOT_FRAME and DEMO=0.",
            ),
            e(
                "SHOT_AT=<x>,<z>",
                "Stand player one at that point of the place the world is in (metres, decimals allowed), facing +x, so a capture can look at somewhere that is not a start: SHOT_AT=772,-4 with --arena pinewood --open is the foot of the Waterfall. A third number is the height to look down from; over the Underfall two numbers stand on the grass of the bowl, and a third under 190 stands in the pit. A round start puts fighters back on their marks, so in a fight or a course it does nothing.",
            ),
            e(
                "SHOT_AT2=<x>,<z>",
                "The same as SHOT_AT, for player two: two fighters stood where a capture wants them.",
            ),
            e(
                "SHOT_FACE=<a>,<b>",
                "Turn player one to face a degrees round from +x toward +z, and player two b: SHOT_FACE=180 faces player one along -x. After SHOT_AT and SHOT_AT2, which face +x.",
            ),
            e(
                "SHOT_BARE=1",
                "Hide the whole HUD, the crosshair too: a capture of the place and the fighters in it, with nothing laid over them.",
            ),
            e(
                "SHOT_EYE=<x>,<y>,<z>,<tx>,<ty>,<tz>",
                "Put the camera at (x, y, z) looking at (tx, ty, tz), in metres in the place the world is in, whatever the fighter is doing -- a capture of something no fighter's camera frames, such as the Sleeper's horn arch: SHOT_EYE=560,300,470,690,240,370 SHOT_AT=700,0 with --arena pinewood --open. What is loaded follows the camera.",
            ),
            e(
                "SHOT_CART_EYE=<x>,<y>,<z>[,<h>]",
                "With a cart (--cart), a camera that goes with it: that far from its middle in metres in the world, looking at a point h over it. A capture hook only.",
            ),
            e(
                "SHOT_CREW=<class>,...",
                "With --quarry --crew, the five classes that hunt it, in seat order (the ones that move, for any not named): a film with no Elementalist, whose fire stands in front of the tail.",
            ),
            e(
                "SHOT_CART_LASH=2,3",
                "With --cart, those seats start lashed to the mast, for a picture of more of them than a script can drive. A capture hook only.",
            ),
            e(
                "SHOT_CART_GUNNER=1",
                "With --cart, the cart starts open with player one between its engines. A capture hook only.",
            ),
            e(
                "SHOT_AIM_PLATE=<n>",
                "With SHOT_PRESS against the quarry, player one keeps the crosshair on plate n, or on the socket under it once it is off. A capture hook only.",
            ),
            e(
                "SHOT_CRACK=<n>",
                "With --quarry, plate n is cracked from the start, for a picture of the Reaver's Lever going into it. A capture hook only.",
            ),
            e(
                "SHOT_STRIP=2,3,4",
                "With --quarry --cart, those plates are off from the start. A capture hook only.",
            ),
            e(
                "SHOT_CART_TOW=<x>,<z>",
                "With a cart, an iron that bites the ground is towed at that many metres a second, for a picture of the cart dragged before the quarry runs. A capture hook only.",
            ),
            e(
                "SHOT_LIT=<n>",
                "Player one has lit the first n rests of the Underfall's climb, for a picture of what the climb shows from there. A capture hook only.",
            ),
            e(
                "SHOT_CLIMB=up",
                "Start a hunt with the creature at the proving ground's west platform, side on to the camera, already getting up it; SHOT_CLIMB=down has it on the platform, getting down. Pair it with SHOT_FRAME to land partway through, and DEMO=0.",
            ),
            e(
                "SHOT_FALL=1",
                "With SHOT_AT, leave player one in the air at that point and height, falling, rather than on whatever is under it -- a capture of a ledge being caught: SHOT_AT=20,6.55,10.4 SHOT_FALL=1 SHOT_FRAME=40 SHOT_YAW=-1.57 DEMO=0 with --arena range lands on the hang from the tower's north face. SHOT_FALL=2 does the same for player two (with SHOT_AT2), and SHOT_FALL=12 for both.",
            ),
            e(
                "SHOT_BRACKEN=x,z[,degrees]",
                "Stand the first creature (the Brackenmaw on --underfall) at that point of the place, in metres, facing that many degrees round from +x toward +z, for a picture of it where the Lip's rim hides it: SHOT_BRACKEN=-12,134,0 DEMO=0 SHOT_FRAME=40 --underfall puts it beside the herd, 110 m from the spawn. A capture hook only, as SHOT_AT is; nothing in the simulation reads it.",
            ),
            e(
                "SHOT_STONE=stamp|crack|hurl[,from]",
                "Make the first awake stone creature that has that attack begin it toward player one on simulation frame from (default 40) and every 300 frames after, aimed as the brain aims one (a stamp up close, the others at the end of its reach): a picture of a stone attack's tell. Stand a fighter by the creature's home with SHOT_AT (it wakes when somebody is near) and land partway into the windup with SHOT_FRAME: SHOT_AT=-58,110,15 SHOT_YAW=3.1416 SHOT_STONE=stamp,40 SHOT_FRAME=70 DEMO=0 --underfall --novice. A capture hook only, as SHOT_AT is; nothing in the simulation reads it.",
            ),
            e(
                "SHOT_BRED_FREE=<frame>",
                "With SHOT_BRED, stop holding the creatures from that frame on, so that a blow struck on one stays struck: for filming a fight with them. They stay where they were put and begin nothing.",
            ),
            e(
                "SHOT_BRED=metres,apart,row,...",
                "Stand up to four bred creatures, named by their row of the breeder's table, in a rank that many metres ahead of player one and apart from each other, turned three quarters to them, and hold them there; every other kind counts as slain. A sheet of them from the fighter's own camera: SHOT_BRED=9,3.8,4,5,6,7 SHOT_AT=-24,134,20 SHOT_FACE=90 SHOT_YAW=1.5708 DEMO=0 --underfall --novice. A capture hook only, as SHOT_STONE is; nothing in the simulation reads it.",
            ),
            e(
                "SHOT_BRED_MOVE=<move>,<frame>",
                "With SHOT_BRED, hold the creatures that many frames into that move, if they have one, to see a windup or a strike: SHOT_BRED_MOVE=Gore,14. dead,<frame> holds them that many frames after death: the fall, or (600) the carcass lying. A capture hook only.",
            ),
            e(
                "SHOT_BOXES=1",
                "Draw the boxes a blow is tested against as lines over the bred creatures' grown bodies (crates/game/src/bredskin.rs), to see how near the drawn skin is to what is hit.",
            ),
            e(
                "SHOT_HUNTER=degrees,metres,height",
                "Put the camera round the dying hunter on the Underfall's wake ledge (crates/game/src/hunter.rs): that many degrees round, metres off and metres up. A capture hook only.",
            ),
            e(
                "SHOT_NO_HUNTER=1",
                "Leave the dying hunter and the lantern out, to measure what they cost.",
            ),
            e(
                "SHOT_HURT=frame,percent[,frame,percent...]",
                "From that simulation frame on, take every creature alive down to that much less than its full health: a picture of the health bars just struck (SHOT_FRAME two frames later, while the pale slice and the flash are up) or nearly dead (a large percent, and a later frame). SHOT_HURT=200,4 SHOT_FRAME=202 DEMO=0 with --hunt ridgeback. A capture hook only, as SHOT_AT is; nothing in the simulation reads it.",
            ),
            e(
                "SHOT_NOVICE=X@60,HURT@100:30,Z@150",
                "With --novice, press the Novice's X (take; before a hunter at the top, ask and then confirm) and Z (salve) at those simulation frames, set player one's health to the number after the colon (HURT), or stand player one a metre off the nth piece lying about (NEAR@5:4 is the fifth, facing it -- the wreck is laid on the first frames, so give it a frame after 1): a capture of a take and a salve without a person at the keys. SHOT_NOVICE=NEAR@5:4,X@600,HURT@800:30,Z@900 DEMO=1 SHOT_PRESS=_:99999 SHOT_RENDER=150,200,270. A capture hook only; the simulation does not read it.",
            ),
            e(
                "SHOT_MEAL=GIVE@120:16,FEED@300:16",
                "In the valley with --dev, at those simulation frames give the bag a part of that creature (GIVE) and feed it to the morph (FEED), or its egg (EGG, HATCH): a capture of a meal without a person at the keys. A capture hook only; the simulation does not read it.",
            ),
            e(
                "SHOT_TRAIL=40*-16,118,200",
                "Lay the wounded hunter's trail for a picture, on the drawing side only: x,z,deg[,b|d] entries in map metres, several with semicolons between, deg from +x; blood and drag in turn unless said; n*x,z,deg is n marks walked on from there, four metres apart. They are drawn in place of the world's own marks. A capture hook only; the world is not written and the play tool does not name them.",
            ),
            e(
                "SHOT_MORPH=NEAR@5:1,X@6,Z@20,FIGHT@30:60",
                "With --morph, press X (take) and Z (feed; F is the same, for --novice --morph, where Z is SHOT_NOVICE's salve and X is either hook's take) at those updates (drawn frames, counted as SHOT_RENDER counts them), stand player one a metre off the nth part lying about (NEAR@5:1), three metres off the cage (CAGE@5), count n seconds of fighting to the morph's hunger without a fight (FIGHT@30:60), set player one's health (HURT@9:30), or put the Brackenmaw, awake, that many metres off (BEAST@60:16). SHOT_MORPH=NEAR@5:1,X@6,CAGE@8,Z@20 DEMO=1 SHOT_PRESS=_:99999 SHOT_RENDER=150,200. A capture hook only; the simulation does not read it.",
            ),
            e(
                "SHOT_STRUCK=hit@90",
                "Player one takes a blow on that simulation frame, for a picture of a fighter struck where nothing is there to strike them: hit, heavy, stagger or held, and several with commas between (hit@90,heavy@200). It sets the state alone: no knockback, no damage and no sound. A capture hook only; the simulation does not read it.",
            ),
            e(
                "SHOT_SPLASHES=n,x,z[,age[,kind]]",
                "Hold n splashes of one age (frames, default 8) on the water, three metres apart from that point of the map: a picture or a frame time with that many at once. kind 0 is a shot going in, 1 a shot run out under water, 2 a swimmer's dodge. A capture hook only; the simulation does not read it.",
            ),
            e(
                "SHOT_MOVE=<move>",
                "Start a hunt with the creature winding up that move at player one (the Ridgeback's bite, stomp, sweep, charge, slam, kick, spray; the Mireback's spew, flop, tongue, belch, backwash, inflate, wallow, a lob aimed at player one; the Sandmaw's rise, breach, undertow, spit, lash, swallow, sound, from under the sand or standing as the move is thrown; the Pair's pounce, rake, swat, feint, ambush, trip, twin -- both cats, either side of you; the Broodmother's stab, lunge, slam, screech, web shot, web line; the Mantis's scythe, second slash, lunge, guard, leap, dive, flare, pivot, prayer, ready; the Veilstalker's lunge, spear, rake, pounce -- off a trunk top -- quill, smoke, mimic; the Galewing's stoop, talon, downwash, volley -- from its cruising height -- screech, buffet, hop -- on the plateau; the Siegeshell's footfall, stamp and drag on a foot in front of you, shed off its flank, plough down the valley behind you, shrug, shiver, and the beam at the siege line), so a capture can look at its floor marker. A pack puts one body of a kind that throws it there instead, and --hunt gnawers with SHOT_MOVE=pile calls a pile-on on a ring of them; --hunt hornback lays each of the herd's moves out (charge at a boulder, best with SHOT_YAW=1.57; bellow, hook, guard, trample, shoulder, kick, buck). Pair it with SHOT_FRAME and DEMO=0.",
            ),
            e(
                "SHOT_PRESS=R:20,_:2,R:3",
                "With DEMO=1, press keys for player one from the first frame, a step at a time -- keys joined with + (L, M, R, E, Q, SPACE, SHIFT, W, A, S, D; _ is nothing), a colon, and how many frames -- and then nothing, so a capture can land on any move held or tapped. SHOT_LOOK is the pitch to look at, in the wire's units (negative looks down); a step may name Y<degrees> among its keys to face that way from there on. Pair it with SHOT_FRAME, or SHOT_REC to film it from the camera that looks there.",
            ),
            e(
                "SHOT_STAND=<n>",
                "With DEMO=1 against the quarry's tail, player one stands where he is till frame n and only then plays, for a film of the ground breaking under him (--heave --quarry).",
            ),
            e(
                "SHOT_PRESS2=_:76,L:2",
                "The same script for player two (2026-12-16), from the same first frame, so a capture can have somebody doing something to the fighter it is filming -- an attacker for a Plunge to stop, a jumper for Gallows to meet. A step may also name a pitch, P<units> among its keys (P-8192+L:2 looks down an eighth of a turn as it presses), for either script, and so may H<degrees>, which looks that way from +x from then on, and HAUL, OPEN, LASH, FIRE1, FIRE2, CUT1 and CUT2, the cart's words, said on the step's first frame. SHOT_LOOK2 is player two's first pitch; he faces player one.",
            ),
            e(
                "SHOT_LOG=1",
                "Print a line to stderr on every frame the Shadow Reaver's picture on a body changes -- marks, a hold breaking, the Sentence going on and off, an echo, a cash-in, a Plunge -- so a SHOT_PRESS capture can be asked for by the frame it is wanted on (2026-12-16). Pair it with a long SHOT_FRAME and read the log; `cargo run -p sim --example shotplan` does the same off the simulation alone.",
            ),
            e(
                "SHOT_BLOOD=1",
                "With the Blood mage as player one, start her in front of her own work -- three thralls and a heart out ahead on her ground, and the Black vines to one side -- so a capture can look at them without playing up to them. Pair it with SHOT_FRAME and DEMO=0. SHOT_BLOOD=swim starts her sunk in her ground too, for SHOT_FRAME=0; SHOT_BLOOD=ground stages nothing but her ground under her and her heart meter full. SHOT_BLOOD=trail stages a bleed's trail instead -- five stains a stride apart across her view six metres out, the other fighter at its end -- for a spike setting off the chain.",
            ),
            e(
                "SHOT_REAP=1",
                "Start with player two six metres in front of player one and the Reaping just begun on him -- five copies of a Shadow Reaver's shadow, the picture of her cash-in at a full tally -- so a capture can look at it without playing a whole tally up. In a hunt, SHOT_REAP=leg and SHOT_REAP=back start it on the creature instead -- on a leg, or on top of its back. SHOT_FRAME picks the moment; pair it with DEMO=0.",
            ),
            e(
                "SHOT_TALLY=n",
                "Start with player two six metres in front of player one carrying n of the Shadow Reaver's marks, held a long time so a capture can look at them. SHOT_TALLY=full is all five (the bright ring and crown), flicker five in the last of their hold, broke a full tally that has just gone all at once, sentence the Sentence's death mark with half its time left, echo the Sentence just gone off. A distance and an angle may follow -- SHOT_TALLY=4@15@25 is four marks, fifteen metres off, twenty-five degrees round from her facing toward +z -- so a capture can compare four with five at any range. Pair it with SHOT_FRAME (a small one) and DEMO=0.",
            ),
            e(
                "SHOT_PORTRAIT=seat,angle,distance,height",
                "Take the camera off the fight and put it distance metres from that seat's fighter (0 is player one), angle degrees round from straight in front of them, looking at height metres above their feet -- how a character is looked at as a piece of art: SHOT_PORTRAIT=0,25,2.4,1.0 is the Shadow Reaver head to foot, 0,20,0.9,1.62 her face. Pair it with DEMO=0 and SHOT_FRAME, and --look brushed for the painted picture.",
            ),
            e(
                "BODIES=0/4 cargo test --release -p game --bin game bodies_digest -- --ignored --nocapture",
                "A line for every grown body: how many vertices, and one number for the whole of it at the detail the game draws. Run before and after a change to how a body is grown, and compare. BODIES=<share>/<shares> does one share of them, to run several side by side; left out, it does them all.",
            ),
            e(
                "GROWN_OBJ=1 cargo test -p game --bin game grown_obj",
                "Write the grown Ridgeback's mesh to target/grown.obj, to look at outside the game: what --grown-creatures draws, before the skin's detail. GROWN_OBJ=<species> (galewing, mantis, ...) writes that species' to target/grown_<species>.obj.",
            ),
            e(
                "GROWN_LINES=1 cargo test -p game --bin game grown_lines",
                "Grow every stage of the crossbreed lines (exploration 0032: each formed creature fed toward the next, and one backcrossed) to target/lines/<line>_<stage>.obj, coloured, with target/lines/lines.tsv saying what each stage is; art/blender.sh art/lineage.py renders them into strips.",
            ),
            e(
                "BRED_DUMP=1 cargo test -p game --bin game bred_dump",
                "Print the bred Ridgeback's, Galewing's and Mantis's parts: each box's middle, half-size and axis, for comparing a bred body with its species table. BRED_DUMP=<line>:<stage> prints one stage of a crossbreed line instead, with its hand edits.",
            ),
            e(
                "BRED_GAIT=<line>:<stage>,... cargo test -p game --bin game bred_gait",
                "Write a crossbreed stage's (or cast:<Name>, one of the cast's genomes) body boxes at eight points of its slowest gait to target/gait/, coloured by what each part is; art/blender.sh art/gait.py renders each gait as a strip of its cycle, side on over a top view, for judging whether it can move.",
            ),
            e(
                "BRED_ATTACK=<line>:<stage>,... cargo test -p game --bin game bred_attack",
                "Write each damaging move of a crossbreed stage (or cast:<Name>) as its body boxes at five points from rest through windup and strike to target/gait/, the striking parts yellow and a cried move's cry in the name; art/blender.sh art/gait.py renders them as strips.",
            ),
            e(
                "GROWN_STAGES=0,3,6",
                "With GROWN_LINES: grow those stages of the lines alone. A stage with hand edits (game::touch, exploration 0033) is written twice, the breeder's body as <line>_<stage>_raw.obj beside the edited one.",
            ),
            e(
                "SHOT_BEAST=angle,distance,height",
                "The same round the hunt's creature: the camera distance metres from it, angle degrees round from the way it faces, looking at height metres above its feet. With --painted-cast it shows a creature's brushwork; SHOT_SPIN turns it.",
            ),
            e("SHOT_PITCH=<radians>", "Start the camera at a known pitch."),
            e("SHOT_YAW=<radians>", "Start the camera at a known bearing."),
            e(
                "SHOT_NOWATER=1",
                "Turn off wading and swimming (every water depth walks as dry land), for a before picture of the water from the same build. A capture hook only.",
            ),
            e(
                "SHOT_DIST=<metres>",
                "Pull the camera in for a capture. The arena default of eleven metres makes a pose unreadable.",
            ),
            e(
                "BIND_POSE=1",
                "Start with the skeleton frozen at rest, for checking proportions.",
            ),
            e("OVEN=1", "Start with the Oven open."),
            e(
                "OVEN_SEARCH=<text>",
                "Start the Oven with a search already typed.",
            ),
            e(
                "ARENA_SETTINGS=<path>",
                "Use a different settings file. How two people share one machine.",
            ),
            e(
                "ARENA_REPLAYS=<folder>",
                "Where Y, Save replay and --record put replays, instead of ~/.config/arena/replays/.",
            ),
        ],
    },
    Section {
        title: "Working on it",
        in_browser: false,
        blurb: "",
        entries: &[
            e(
                "cargo test --workspace",
                "Everything. Determinism, combat, feel, camera, the Oven.",
            ),
            e("cargo clippy --workspace --all-targets", "Lints."),
            e("cargo fmt --all", "Format."),
            e(
                "docs/design/README.md",
                "What is decided, open, and parked.",
            ),
            e(
                "docs/design/feel-log.md",
                "What was tried, and what it felt like.",
            ),
            e(
                "docs/design/monsters.md",
                "The Ridgeback: the fight, the ride, the control algorithm, and how the fight is measured.",
            ),
        ],
    },
];

/// The whole manual, as text.
pub fn render() -> String {
    let width = SECTIONS
        .iter()
        .flat_map(|s| s.entries.iter())
        .map(|e| e.invocation.len())
        .max()
        .unwrap_or(0)
        .min(32);

    let mut out = String::from("\nArena prototype — everything you can type\n");
    for section in SECTIONS {
        out.push_str(&format!("\n{}\n", section.title.to_uppercase()));
        if !section.blurb.is_empty() {
            out.push_str(&format!("  {}\n", section.blurb));
        }
        for entry in section.entries {
            if entry.invocation.len() > width {
                out.push_str(&format!(
                    "  {}\n  {:width$}  {}\n",
                    entry.invocation, "", entry.what
                ));
            } else {
                out.push_str(&format!("  {:width$}  {}\n", entry.invocation, entry.what));
            }
        }
    }
    out.push('\n');
    out
}

/// The controls panel for the browser build, as HTML.
///
/// The second rendering of the same tables, after the manual text, and it
/// exists for the same reason that one does: the page a link
/// leads to is the first thing a person who has never seen this game reads, and
/// a hand-written copy of the controls on that page would be wrong by the next
/// time a key moves. There is nowhere for it to disagree.
///
/// Only the sections marked `in_browser`. A page that offered somebody
/// `cargo run -p game` would be telling them to do the thing they followed a
/// link to avoid.
pub fn browser_help() -> String {
    let mut out = String::new();
    for section in SECTIONS.iter().filter(|s| s.in_browser) {
        out.push_str(&format!("<section>\n<h3>{}</h3>\n", escape(section.title)));
        if !section.blurb.is_empty() {
            out.push_str(&format!(
                "<p class=\"blurb\">{}</p>\n",
                escape(section.blurb)
            ));
        }
        out.push_str("<dl>\n");
        for entry in section.entries {
            out.push_str(&format!(
                "<dt>{}</dt><dd>{}</dd>\n",
                escape(entry.invocation),
                escape(entry.what)
            ));
        }
        out.push_str("</dl>\n</section>\n");
    }
    out
}

/// The three characters that would otherwise close a tag we did not open.
///
/// Several entries are written `--p1 <class>` and `SHOT_FRAME=<n>`, so this is
/// load bearing rather than defensive.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_with_a_placeholder_in_it_stays_text() {
        // `--p1 <class>` and `SHOT_FRAME=<n>` are how this manual writes a
        // placeholder. Dropped into a page unescaped, the browser reads
        // `<class>` as a tag it does not know and swallows the rest of the
        // line -- so the entry that says how to pick a class is the entry that
        // disappears.
        assert_eq!(escape("--p1 <class>"), "--p1 &lt;class&gt;");
        assert_eq!(escape("a & b"), "a &amp; b");
        assert_eq!(escape("plain text"), "plain text");
    }
}
