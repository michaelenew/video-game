# Make every action answer, then measure failure

A satisfying action is many small, separate responses, and the ones that mean "you connected" must play only when you connected. Success-dependent feedback has some study support, one large study found that no feedback and extreme feedback were both worse than a middle amount, and in a game with several players the pause on a hit is a balance rule and not only decoration. "Fun is learning, and boredom is its absence" holds well for challenge and discovery and fails for sense-pleasure and pastime, on its own author's account. No published standard measures "fair" or "punishing", but both can be turned into numbers that a deterministic game can compute from a recorded run, and this report proposes some. No single published number predicts how movement feels. Nine schools of design thought reduce to about five working principles, which is a mental model and not a tested finding. Most of the evidence is thin: search excerpts, one small study, and designers' own accounts.

## How far to trust each sentence

Each claim carries a tag, and the tag is part of the claim.

| Tag | Meaning |
| --- | --- |
| **(read)** | A researcher opened the source itself. Some pages were opened through a tool that summarises them, so a number should be re-checked before a test depends on it. |
| **(excerpt)** | Seen only as a search result's summary or quotation of the page. The wording and numbers are unverified. |
| **(recalled)** | Model memory, not checked. A lead only. |
| **(repo)** | Read in this project's own code or documents. |
| **(ours)** | This report's synthesis or proposal. No source says it. |

The newest research round on juice and on player-experience questionnaires opened no pages at all. Several Juul, Portal, Bungie and Hayashida claims below are marked (read) because an earlier confirmation pass read them directly, although today's round could not reopen some of them.

## A good action is a stack of switchable responses

"Juice" means the extra responses that signal an event: the sound, the flash, the shake, the flinch. The breakdowns agree that these are cheap, separate and can be switched on one at a time. Vlambeer's talk adds about thirty tweaks to a dull shooter one by one, including muzzle flash, enemy knockback, lasting debris, camera lead and a short pause on a hit **(excerpt)** ([write-up](https://theengineeringofconsciousexperience.com/jan-willem-nijman-vlambeer-the-art-of-screenshake/)). Dead Cells builds a critical hit from a one-frame freeze, a brief slow motion, a blood spray and its own sound **(excerpt)** ([80.lv](https://80.lv/articles/interview-with-the-developers-of-dead-cells)). Doom (2016) gives enemies graded reactions from a twitch to a full stagger **(excerpt)** ([Game Developer](https://www.gamedeveloper.com/design/cyber-demons-the-ai-of-doom-2016-)). God of War's axe recall was prototyped early, and the axe wiggles in place before it tears free **(excerpt)** ([PowerUp](https://powerup-gaming.com/2018/03/31/god-of-war-leviathan-axe/)). The closest thing found to a study of a hook shot is Flinthook, whose hook reaches full length in two frames because it "had to be really fast and decisive" **(excerpt)** ([Game Developer](https://www.gamedeveloper.com/design/designer-interview-crafting-i-flinthook-i-s-hookshot-wasn-t-easy)).

The video by a Blizzard lead designer breaking down a harpoon shot into about ten elements was **not found** after six differently worded searches. Nothing below comes from it. The channel name, the game shown or a watch-history link from whoever saw it would settle it.

### The checklist, with what a miss must not play

A channel is one kind of response. The table is this report's assembly **(ours)** from the breakdowns above. For each action, every row gets "yes", "no" or "deliberately none".

| Channel | On any use, hit or miss | Only on a real hit |
| --- | --- | --- |
| Input | A visible or audible start within the first frames | |
| Your body | Wind-up, release, recovery, recoil | A change that shows resistance, such as the swing held in the target |
| Weapon or projectile | Travel, trail, sound in flight | Sticking, wiggling, rebounding |
| Contact | A wall or floor may answer with a clearly different, quieter sound | Impact spark at the point of contact, impact sound, a stronger variant for a sweet spot |
| The one struck | | Pose change, shake, flash, flinch or stagger, knockback |
| Time | | A short freeze scaled to the blow |
| Camera | A small lean for a big swing | Directional kick or shake |
| Numbers and crosshair | | Damage number, "!" mark, hit confirm |
| Controller rumble | The effort of the swing | A distinct impact pulse |
| Mix | | Other sounds dipped for a rare big event |
| Lasting trace | | Marks, wounds, a broken part |

The rule for a miss is simple: **play nothing that a player could read as contact (ours).** That means no impact sound, no spark, no reaction from the other body, no freeze, no number and no confirm. A blocked or armoured hit is a third outcome and needs its own set, neither the miss nor the clean hit. The best support is a preregistered study of 1,699 people in which amplified feedback that depended on success raised their sense of competence, curiosity and enjoyment **(excerpt)** ([Kao et al., CHI 2024](https://people.csail.mit.edu/dkao/pdf/3613904.3642656.pdf)).

One trap belongs to online play. "Rollback" netcode guesses the other players' inputs, plays on, and rewinds when a guess was wrong. This game already sounds each frame only once, and its code states that a wrongly guessed hit therefore makes its sound **(repo, `crates/game/src/sound.rs`)**. That is a chosen price. It means the miss rule holds for what the simulation knows at the time, not for what turns out to be true.

### With several players, a freeze is a gift to the partners

"Hit stop" or "impact freeze" is the few frames for which bodies hold still when a blow lands. In a duel it is even-handed, because both freeze, and Sakurai's column says it barely changes a one-on-one **(excerpt)** ([Source Gaming translation](https://sourcegaming.info/2015/11/11/thoughts-on-hitstop-sakurais-famitsu-column-vol-490-1/)). With a third player it stops being even. Smash Ultimate shortens the freeze as the player count rises, to 0.925 of normal at three players, 0.862 at four and 0.75 at eight **(excerpt)** ([SmashWiki](https://www.ssbwiki.com/Hitlag)). In Smash, a projectile freezes the one struck and not the shooter **(excerpt)** ([SmashWiki](https://www.ssbwiki.com/Hitlag)). The tag fighter Marvel Tokon reduced assist freeze after complaints of overload **(excerpt)** ([EventHubs](https://www.eventhubs.com/news/2026/mar/03/marvel-tokon-gameplay-changes-feedback/)). No statement was found on how Monster Hunter or any cooperative boss game scopes it.

This game already freezes fighter and creature together, only for heavy blows (a freeze of 8 frames or more), and the creature's clock stops for that time **(repo, `state.rs`, `monster.rs`)**. So one hunter's heavy blow delays an attack aimed at another, which is the owner's stated concern that a freeze is "N-fold" for N players. The owner has ruled that freeze is not to be touched for now **(repo)**. What can be done without touching it is to count how often it happens. If it ever needs changing, the choices are shortening by player count, freezing only the struck body part's picture, or capping the frames a creature can be held **(ours)**.

### Numbers answer "how well did that work"

Capcom added damage numbers to Monster Hunter: World after testing, without adding a health bar, because "knowing how much a given hit damaged a monster so you could learn how to get better" mattered **(read)** ([Vice](https://www.vice.com/en/article/the-developers-of-monster-hunter-explain-what-its-like-to-build-monsters/)). They can be turned off, since testers in Japan were used to reading the animal itself **(excerpt)** ([Game Developer](https://www.gamedeveloper.com/design/how-capcom-designed-i-monster-hunter-world-i-to-feel-approachable-and-alive)). Diablo III marks an exceptional hit by colour, and only if it beats the last marked number, with that record fading by 3% a second **(excerpt)** ([Diablo damage display](https://www.purediablo.com/diablo-3s-damage-display-detailed)). That rule keeps "exceptional" rare as damage grows. The owner's standing rules already fix one stream on the struck body and a "!" only for something the player did **(repo)**, and nothing found argues against them.

### The ceiling is real and its height is unknown

A study of 3,018 players of one action role-playing game found that both no juice and extreme juice lowered play time, experience, motivation and performance, while medium and high did about equally well **(excerpt)** ([Kao 2020](https://www.sciencedirect.com/science/article/pii/S1875952118300879)). A designer at another studio, writing about God of War (2018), says reduced camera shake hurts impact but "greatly improves legibility of targets" **(read)** ([PlayStation Blog](https://blog.playstation.com/2022/10/04/game-developers-explain-what-makes-god-of-war-2018s-combat-tick/)). The opposite error also happens: Capcom lightened the freeze for Monster Hunter Wilds and restored it when players said hits felt weak **(excerpt)** ([GamesRadar](https://www.gamesradar.com/games/monster-hunter/putting-beta-feedback-into-action-monster-hunter-wilds-devs-show-off-improved-hitstop-and-reworked-weapons-that-feel-how-you-remember-them/)). The working rule **(ours)** is to give each event one of four loudness levels (ordinary hit, sweet spot, stagger or part break, kill) and to keep screen-wide effects local to the player who caused them.

## Failure earns its place when the player owns it

### Learning explains some kinds of fun, not all

The MDA paper names eight kinds of fun as a non-exhaustive list **(read)** ([MDA](https://users.cs.northwestern.edu/~hunicke/MDA.pdf)). Raph Koster's "fun is just another word for learning" survives only because he narrows the word. His own slides say "I intentionally excluded a lot of stuff we call 'fun' from the definition", and they list practice, story, meditation and comfort as valid reasons to play that are not "fun" in his sense; comfort, he writes, "is comforting, not fun" **(read)** ([Koster's retrospective slides](https://www.raphkoster.com/wp-content/uploads/2026/07/Theory-of-Fun-10-Years-Later.pdf)). Running the claim against the eight is this report's judgement; no source does it.

| Kind of fun | Does "bored means nothing left to learn" hold? **(ours)** |
| --- | --- |
| Challenge (obstacles) | Holds best, though replaying a mastered course strains it. |
| Discovery (new territory) | Mostly. Returning to a loved view is delight, not learning. |
| Fellowship (company) | Partly. Koster calls social play a game to master that also gives other emotions. |
| Expression (showing yourself) | Partly. Using a known tool to show who you are is not clearly learning. |
| Narrative (drama) | Weakly. A loved story survives a second telling. |
| Fantasy (make-believe) | Largely fails. |
| Sensation (sense-pleasure) | Fails. A good jump can stay pleasant after it is mastered. |
| Submission (pastime) | Fails. Comfort and ritual are not boredom. |

This confirms the owner's doubt **(repo)**. The defensible version is narrower: a challenge with nothing left to improve goes stale unless another pleasure carries it **(ours)**. A finished, easy course therefore needs movement that is pleasant in itself, something to find, or a medal that reopens something to learn.

### Players want some failure, on small evidence

Jesper Juul tested one prototype on 85 self-selected players, 73 of them male. Players who failed some and then finished rated it highest, finishing without failing rated lower, and the second result only approached statistical significance (p=0.06). The firmer result was that feeling responsible for one's own failure went with a positive rating (p<0.016) **(read)** ([Juul 2009](https://www.jesperjuul.net/text/fearoffailing/)). The owner's explanation, that failure shows a goal is worth reaching, fits these results, but no study found tests it against other explanations, such as players simply seeing more of the game. A survey of 244 players reports that good failure is described as learning, shared experience and feeling **(read)** ([Foch and Kirman](https://eprints.whiterose.ac.uk/176162/1/Player_experiences_of_failure_AUTHOR_VERSION.docx)).

### Losing progress and missing a bonus are different costs

No study found compares failure that costs progress with failure that only withholds an optional extra. The difference is clear from a designer's formula all the same. Edmund McMillen, on Super Meat Boy, describes difficulty as the chance of dying times the penalty, and says the penalty became simply the time to restart **(read)** ([Game Developer](https://www.gamedeveloper.com/game-platforms/-i-super-meat-boy-i-s-mcmillen-explains-why-so-hard-)). A missed medal on a course costs retry time and some pride, so it can be very hard without being punishing, provided restart is instant and chosen by the player **(ours)**. Juul's finding concerned losing lives on the way to finishing, so it does not show that missing medals adds enjoyment. Checkpoints are not automatically kinder either: one study of 72 players found checkpoint respawn scoring worst on some measures, which surprised its authors **(excerpt)** ([respawn study](https://ieee-cog.org/2021/assets/papers/paper_70.pdf)).

For optional rewards, designers describe the hard extra as something a player steps up to. Celeste's strawberries are optional difficulty beside an assist mode **(read, via an encyclopedia)** ([Wikipedia](https://en.wikipedia.org/wiki/Celeste_(video_game))). Neon White's designer shows the risk of the opposite kind, that players ignore the extra: "If you just play to win each level without going back to optimize your time, you're not really playing Neon White", and the team restructured the game to steer people toward medals **(read)** ([Vice](https://www.vice.com/en/article/neon-whites-developers-being-too-good-at-their-own-game-caused-real-problems/)). Self-determination theory, a well-studied account of motivation, holds that a reward read as information about your skill supports the wish to play, while one felt as control weakens it **(read)** ([Ryan, Rigby and Przybylski](https://www.rochester.edu/warner/lida/wp-content/uploads/2022/11/02bfe513dd59366750000000.pdf)). A large review, mostly not about games, found that rewards tied to performance can weaken that wish too **(excerpt)** ([Deci, Koestner and Ryan](https://pubmed.ncbi.nlm.nih.gov/10589297/)). So "optional" helps but is not a guarantee. A medal is safest when nothing is locked behind it and it shows the gap to the next tier **(ours)**, which matches the owner's ruling that medals are feedback only **(repo)**.

### Advancement as reward has tradition behind it and no research

No design study was found comparing progression as a reward with a reward as a gate. The difference used here **(ours)** is that a gate blocks something the player already wants until a token is earned, while progression changes what the character is and can do. Online role-playing games often mix them: the class quest is gated by level, and passing it opens new skills **(excerpt)** ([Engadget on Final Fantasy XIV](https://www.engadget.com/2011-10-21-our-interview-with-final-fantasy-xivs-naoki-yoshida-part-2.html)). The likely ingredients of a satisfying class change are that it is announced ahead, chosen, gives a new action usable at once, visibly changes the character and offers somewhere to try it immediately **(ours, untested)**.

## Fair and punishing are two numbers, not one

"Fair" asks whether the failure was the player's doing and understood. "Punishing" asks what it cost. No published standard metric for either was found. Designers publish forgiveness sizes instead: Celeste's code allows a jump 0.1 seconds after leaving a ledge (called coyote time) and nudges the player 4 pixels around corners **(read)** ([Celeste source](https://raw.githubusercontent.com/NoelFB/Celeste/master/Source/Player/Player.cs)). For enemy attacks, one analyst's floor for Dark Souls 3 is 340 milliseconds of warning plus strike, built from the time to perceive, decide and move **(read)** ([Zhang](https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3)).

A deterministic game has an unusual advantage: a recorded run replays exactly, so a tool can change one button press by a few frames and see what would have happened. The table proposes numbers per **stretch**, meaning the play from one safe point to the next. **All of it is (ours).** The thresholds are starting guesses to be set against the owner's ratings, at 60 frames a second.

| Axis | Number | How a tool gets it | Starting flag |
| --- | --- | --- | --- |
| Punishing | **Retry time:** seconds from failure to control | From the replay | Over 1 s on a course |
| Punishing | **Redo time:** seconds of already-beaten play repeated | Safe point to failure point | Over 30 s |
| Punishing | **Cost per clear:** failures times (retry plus redo), plus anything else lost | Sum over a session | Compare stretches; no fixed line |
| Demanding (not unfair) | **Narrowest window** in frames | Shift each press earlier and later until the result changes | 3 or fewer is precision; 4 to 9 tight; 10 or more comfortable |
| Demanding | **Chain length:** tight windows in a row with no safe point | Count from the above | 4 or more |
| Fair | **Warning margin:** first cue to damage, minus reaction (about 250 ms), defence start-up and input delay | Per attack | Below zero means it needs memory or prediction |
| Fair | **Cause on screen:** share of failures whose threat was visible long enough to perceive | Camera and sight tests per failed player | Any unseen cause |
| Fair | **Miss distance:** the smallest change that would have succeeded, in frames or metres | Re-simulate with shifted presses or positions | Report it as "too early", "too late" or "too short" |
| Fair | **Repeat cluster:** failures at one spot by one cause | Count | 5 or more with no change of approach |
| Lenient | **Help rate:** how often a grace rule decided the result | Counter per rule | Cluster at one spot |

A stretch can be demanding, fair and cheap at once, which is what "tough but fair" means. It can also be easy to perform and still punishing. The miss distance matters most here, because the owner has ruled that every movement failure must be explainable along with its fix **(repo)**, and this number produces that sentence directly. What none of these can measure is whether the player *did* understand. That takes a person.

## Published figures calibrate pacing, not feel

### Beat lengths are scarce

The one solid designer-published timing is from Left 4 Dead's pacing controller: hold the peak for 3 to 5 seconds, fade, then relax for 30 to 45 seconds; bosses are exempt **(read)** ([Booth](https://cdn.fastly.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf)).

| Figure | Value | Trust and source |
| --- | --- | --- |
| Halo's nested loops | about 30 s of combat inside a mission script of about 3 min | **(excerpt)** [Engadget](https://www.engadget.com/2011-07-14-half-minute-halo-an-interview-with-jaime-griesemer.html) |
| Monster Hunter Wilds hunt | 10 to 30 min by one outlet, 5 to 12 min by another; they disagree | **(excerpt)** [Kotaku](https://kotaku.com/monster-hunter-wilds-quick-capture-trick-exploit-1851769498), [PowerPyx](https://www.powerpyx.com/?p=270553) |
| Monster Hunter enrage | about 80 s at high rank | **(excerpt)** [wiki](https://monsterhunterwiki.org/wiki/Template:EnrageDataTable) |
| Hades run | about 20 to 30 min | **(excerpt)** [speedrun guide](https://www.speedrun.com/hades/guide/5km0y) |
| Journey, whole game | about 90 min | **(excerpt)** [Inverse](https://inverse.com/article/6931-do-we-really-need-or-want-long-video-games) |

No first-hour timings, room lengths in seconds or spacing of new ideas in seconds were found. The stand-ins for running other games, in order of usefulness, are published movement code (Celeste), community physics guides (Sonic, Mario), speedrun level and split times, achievement percentages (for example, about 27.6% of tracked players finishing Celeste's mountain, from an undated snapshot **(excerpt)** ([Steam](https://steamcommunity.com/stats/504230/achievements))) and publisher statistics. Speedrun times are floors, not typical times. Timing a few first-hour videos by hand would fill the largest gap **(ours)**.

### Movement in body heights

Dividing by the character's height lets a 2D game sit beside a 3D one.

| Measure | Celeste | Sonic (Mega Drive) | Super Mario Bros. |
| --- | --- | --- | --- |
| Time to full speed | **0.09 s** | **about 2.1 s** | not found |
| Run speed | about 8 body heights a second | not converted | about 9 tiles a second |
| Full jump | about 2.5 heights up, 0.36 s to the top | about 0.5 s to the top | not found |
| Trust | constants **(read)**, conversions **(ours)** | **(excerpt)** constants, arithmetic **(ours)** | **(excerpt)** |

Sources: [Celeste code](https://raw.githubusercontent.com/NoelFB/Celeste/master/Source/Player/Player.cs), [Sonic physics guide](https://info.sonicretro.org/SPG:Super_Speeds), [Super Mario Bros. notes](https://kb.speeddemosarchive.com/Super_Mario_Bros.). The Celeste jump figures assume the button is held and that the half-gravity threshold at the top works as remembered.

**No number, or small set of numbers, was found that predicts how movement feels.** The sources do not agree even on response-time thresholds: the often-quoted 50, 100 and 200 millisecond bands were not found on any primary page. Time to full speed separates snappy movement from momentum movement by a factor of twenty between Celeste and Sonic, but that describes a style and does not rank quality **(ours)**. The candidates worth correlating with the owner's ratings are press-to-first-motion, time to full speed, time to the top of a jump, jump height and run speed in body heights, and each gap as a fraction of the longest possible jump **(ours)**. Because the owner suspects movement, spacing and feel may be "one number" **(repo)**, the last of these is the one that joins them.

## Nine schools reduce to about five principles

A questionnaire study asks many players many questions and uses factor analysis, a statistical method that finds which answers move together. That makes it the measured version of this reduction. The results disagree about the count.

| Instrument | What it found |
| --- | --- |
| Player Experience Inventory (PXI) | Ten factors, confirmed independently with 1,518 players; "immersion" separates poorly **(excerpt)** ([Perrig et al.](https://dl.acm.org/doi/full/10.1145/3613904.3642270)) |
| Need satisfaction scale (PENS) | Largely held, except that competence and intuitive controls merge into one **(excerpt)** ([Johnson et al.](https://www.sciencedirect.com/science/article/abs/pii/S1071581918302337)) |
| Game Experience Questionnaire | Its seven claimed factors failed two validations **(excerpt)** ([Law et al.](https://research.aalto.fi/en/publications/systematic-review-and-validation-of-the-game-experience-questionn/)) |
| GUESS | Nine factors **(excerpt)** ([Phan et al.](https://portfolio.erau.edu/en/publications/the-development-and-validation-of-the-game-user-experience-satisf/)) |

Three such instruments also correlate strongly with each other, at about 0.7 to 0.8, and those authors suggest a single engagement measure would do **(excerpt)** ([Denisova et al.](https://www-users.york.ac.uk/paul.cairns/pubs/Denisova_CHIPLAY16.pdf)), which the PXI validation rejects. No pooled analysis across instruments was found, so **no measured minimal set exists**.

The reduction below is **(ours)**. Two of the nine "schools", the MDA framework and the formal vocabularies, drop out first: they are languages for naming things and make no claim about what must be right. The other seven (game feel, level design as teaching, flow, fun as learning, self-determination theory, failure and fairness, pacing) reduce to five.

| Principle | In plain words | Schools it absorbs | Nearest measured factors |
| --- | --- | --- | --- |
| 1. Readable cause and effect | I can see what to do, do it, and see what happened. | Feel and juice, teaching by space, flow's feedback, fairness | Ease of control, clear goals, progress feedback |
| 2. Visible growth | I am getting better, and the result is mine. | Learning, flow, competence, teaching, fairness | Mastery, challenge |
| 3. Own choice | There was more than one way, and I picked. | Self-determination, open-ended level design | Autonomy, creative freedom |
| 4. An open question | Something is still unresolved: a skill, a place, an outcome. | Learning, pacing, discovery | Curiosity (measured by PXI only) |
| 5. Shape and cost over time | Pressure rises and rests, and failing costs the right amount. | Pacing, failure | **None** |

These are **not independent**. Principles 1 and 2 merge in PENS, and 2 and 4 share the learning school. Principle 5 is the striking case: the questionnaires are filled in after play and have no factor for the shape of a session. Memory also over-weights peaks and endings **(excerpt)** ([Gutwin et al.](https://www.benlafreniere.ca/assets/papers/p5608-gutwin.pdf)). A sixth thing is measured but left almost unconstrained by the schools: the pull of the world itself, meaning its look, fiction, meaning and company (audiovisual appeal, immersion, meaning, relatedness).

### The free directions, held loosely

A "free direction" is a choice that no school constrains, where the designer may do as they like. By elimination **(ours)**, these include the theme, setting, art style and tone; *which* actions exist (the schools govern how actions connect and are learned); the shape of the creatures and the world; and what the game means outside play. No instrument has a factor for originality.

Some studies support a little of this with null results. Changing the objective difficulty-to-skill ratio did not change enjoyment in a preregistered experiment **(excerpt)** ([Cutting et al.](https://royalsocietypublishing.org/rsos/article/10/2/220274/91884/Difficulty-skill-balance-does-not-affect)), violent content did not add enjoyment once competence and choice were accounted for **(excerpt)** ([review](https://selfdeterminationtheory.org/wp-content/uploads/2014/04/2010_PrzybylskiRigbyRyan_ROGP.pdf)), and cosmetic customisation raised identification without raising fun in a study of about 24 **(excerpt)** ([study](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8765231/)). **This evidence is weak.** The studies are mostly single short sessions rated by the players themselves, some have counter-results, and failing to find an effect does not show there is none. "Free" here means "not yet shown to matter in the short run".

## What was looked for and not found

The Blizzard harpoon video was not found. Also not found: a postmortem saying juice was removed because players could not read a fight; how cooperative boss games or tag fighters decide who freezes; design testimony on damage numbers from MapleStory, Ragnarok Online, League of Legends or Borderlands; a study of costly failure against withheld bonuses; research on progression as reward against gate, or on what makes a class change satisfying; a standard metric for fair or punishing; Celeste room lengths, Souls fight durations, Monster Hunter warning lengths and first-hour timings; any number that predicts movement feel; a minimal factor set across questionnaires; and studies of which factors keep players over weeks. Koster's book, Juul's book, the full PXI paper and the GameFlow and Lazzaro primaries were not opened in the newest round.

## What this changes for the project

The research page already in the repository lists weak places, including an unbuilt reaction-limited fairness bot and no owner-rated stretches **(repo, `docs/design/feel-and-engagement.md`)**. These steps are small, change no feel value, and respect the standing rulings. All are **(ours)**.

| Step | What it is | Done when |
| --- | --- | --- |
| 1 | Fill the channel table for three actions: one light click, one heavy blow on a creature, one hook or chain. | Each cell reads yes, no or deliberately none, and empty cells go to the owner. |
| 2 | Add a check that a whiffed attack produces no contact sound, number or freeze, run beside the same attack landing. | A test fails if the miss shows any contact channel. |
| 3 | Count the frames a creature spends frozen in a multi-hunter fight, and how often that delays an attack on another hunter. | A number per fight; no tuning change. |
| 4 | On one movement course, compute miss distance by re-simulating with shifted presses. | Each failure reads "too early by 4 frames" or similar. |
| 5 | List retry time and redo time for each part of each course, from the existing restart and checkpoints. | A table; anything over the starting flags is shown to the owner. |
| 6 | Compute the warning margin for every creature attack, as the first half of the owed fairness bot. | Attacks below zero are listed. |
| 7 | Ask the owner to rate about ten stretches and movement clips, then compare the candidate movement numbers against those ratings. | It is known which numbers, if any, track the owner's judgement. |
| 8 | If the harpoon video can be located, add its elements to the channel table as a sourced column. | The link or channel name is in hand. |
