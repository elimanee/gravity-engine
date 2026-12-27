# Gravity Engine

A 2D physics sandbox built with Rust, [macroquad](https://github.com/not-fl3/macroquad) and [rapier2d](https://rapier.rs/). Drop images, spawn shapes or fetch retro web buttons — everything becomes a rigid body you can throw, pull, spin and blow up.

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)
![Static Badge](https://img.shields.io/badge/Claude-yes-green?logo=claude)
![Version](https://img.shields.io/badge/version-3.7-8b78ff)

**[Play it in your browser](https://elimanee.github.io/gravity-engine/)**, or [download it](#download) for Linux and Windows.

![Title screen: the logo and the keys to begin with, and in the corner TuturuFR's cat, white with black lines on a red tile](docs/screenshots/title.png)

The cat in the corner is the one of [tuturufr.com](https://tuturufr.com), its author's site. Click it.

| Sandbox | Settings drawer (Space) | Tool picker (Tab) |
|---|---|---|
| ![Sandbox](docs/screenshots/sandbox.png) | ![Settings](docs/screenshots/settings.png) | ![Tools](docs/screenshots/tools.png) |

## What's new in 3.7: the 3D sandbox, shadows, and a cat

![The 3D sandbox at dusk: a spiral of coloured dominoes on a tiled floor, the outer turns already fallen, the wave of them going round, a block with a cat's face in the middle; below, the row of things to put down](docs/screenshots/3d-sandbox.png)

- **The 3D sandbox** (Library → *3D*, or `--3d=sandbox`): 3D **without Sonic**. Fly about, **grab things with the mouse and throw them**, put down crates, balls, barrels, dominoes, planks, beach balls, steel balls, skittles and cat blocks, fire balls, blow things up, **stop time**, change the **gravity**. Five scenes to start from: a playground, a spiral of dominoes, bowling, a tower, an empty floor. `O` brings in **the character you play**, and takes them out again; it does in the 3D zone too, to fly over it.
- **The 3D worlds look better**: the **sun casts shadows** of everything (`H` turns them off and on; they are dropped by themselves on a computer too slow for them), a sea with waves that glitter, islands, grass, flowers and palms, dust, sparks, smoke, and wind streaking past at speed. The camera can be **tilted and brought closer** (right-drag, the wheel, a controller's right stick).
- **TuturuFR's cat**, from [tuturufr.com](https://tuturufr.com), signs both programs: on the title screen, the studio's first page, the help and the windows' icon. Click it. There is a block with it on in the 3D sandbox too.
- **The studio and the game's panels fit any window**, whole in a small one and bigger in a large one, and the studio's **Sounds** page has a list to choose from, where your files can be dropped.
- `Esc` in an act opens the library **with the act waiting** behind it; in the sandbox it asks to be pressed twice before it quits.
- Fixed: a jump that sometimes did nothing in 3D on screens faster than 60 Hz, and the character falling through the ground when the window was resized during an act.

## What's new in 3.6: the 3D mode, characters of your own and mechanisms

| The endless 3D run | The 3D zone |
|---|---|
| ![Sonic, built from simple shapes, running on a green checkered road over the sea, his shadow beside him, through a line of rings; flowers and grass along the edges, two badniks and a loop ahead](docs/screenshots/3d-run.png) | ![Sonic and his shadow on an earth track in green hills, a block with a cat on it, a stack of crates and a big ball beside it, a loop with its shadow, a platform and palm trees beyond](docs/screenshots/3d-zone.png) |

- **Sonic in 3D** (Library → *3D* or *Sonic* → *3D run* or *3D zone*, or `--3d=run` / `--3d=zone`), with the 2D game's physics carried over: the same acceleration, braking, friction, jump, rolling and spin dash, slopes that speed him up and slow him down, and the momentum rules (holding the way he goes keeps his speed over jumps and rolls). He runs along whatever is under his feet, **round loops and up walls** when he is fast enough, and turns smoothly so a bend keeps his speed. The camera follows him, and stands off to the side of a loop to show him all the way round. Every character plays, with their own move (Tails flies, Knuckles glides, Amy swings her hammer, Sonic.exe teleports).
- **The 3D run**: an endless road over the sea, **a new one every run**, made as you go. It bends, climbs, dips and leans into its bends, with ramps over gaps, loops (coming out beside the way in), springs up to a higher road, dash panels, lines of rings and badniks. Holding forward alone follows the road; steer to pick up rings and dodge. Fall off and the run is over; your record is kept.
- **The 3D zone**: green hills to roam freely, ringed by mountains, with a loop, ramps, platforms reached by springs, rings, badniks and trees, and **things to knock over**: a stack of crates, barrels and a big ball (3D physics with rapier3d). `N` drops another, `B` blows up everything near.
- **Your own 3D models**: the characters, badniks, rings and springs can be drawn from a model pack made for *Sonic Robo Blast 2* (MD3 models, with their animations and their colours), put in your `sonic/` folder; see [3D models](#3d-models). Without one, they are built from simple shapes, as in the pictures. *(No models from any game are included.)*

![The studio's page: three cards, Characters with three made-up characters running, Sprite regions with a sheet of Sonic's pictures, one of them boxed with its centre, and Sounds with a row of bars like a sound wave; under the middle one, buttons for Sonic, Tails, Knuckles, Amy, Exe and the zone, and under the first, TuturuFR's cat on its red tile](docs/screenshots/studio.png)

- **The studio** (`gravity_studio`, beside the game): the character editor, the sprite region editor and the game's sounds are a program of their own, opened on a page to choose between them. The game's buttons for them (Library → Sonic → *Characters*, *Edit sprite regions…*) open it, and the game reads the characters, sheets and sounds again when it is closed. See [The studio](#the-studio).
- **Sounds of your own for the Sonic game**: the jump, rings, springs, badniks, monitors, star posts, the signpost, the tally, drowning and the rest (27 sounds) can play from WAV files you provide. A rip of Sonic 1's sound effects, named by their sound test numbers (`S1_A0.wav`…), is **recognised as it is**: *Sonic sounds…* in the settings opens the studio's Sounds page, whose *Add sounds…* takes the WAVs or the zip they came in (or drop them on it), and 26 of the 27 play from it at once. The page lists them all, to listen to each and choose another file or the game's own. See [Your own sounds](#your-own-sounds). *(No sounds from any game are included.)*

![The character editor: Ember, an orange character drawn like Knuckles, boosting in the preview; beside it its colours, its physics (faster, quicker, floatier in the air) and its four moves: an air dash and a glide on the jump button, a stomp and a boost on X, and it is a ring magnet](docs/screenshots/character-editor.png)

- **Characters of your own** (in the studio, or Library → Sonic → *Characters*): give one a name, the look of a built-in character in **colours of your choosing**, how it runs and jumps (top speed, acceleration, jump, gravity, air control), and **up to eight moves to mix**, each on the jump button (in the air) or on `X`: a **double jump**, an **air dash**, a **homing attack** that goes for the nearest badnik or monitor (and bounces off it, ready for the next), a **stomp** straight down that breaks the badniks where it lands, something to **throw** that breaks badniks and monitors, Sonic Mania's **drop dash**, Sonic CD's **peel out**, Sonic 3's **insta-shield** and **bounce**, a **wall jump**, a **boost** with its gauge, and the built-in characters' own: flying, gliding (climbing or not), the hammer and the teleport. Each has its setting (how high, how fast, how far). They can also be a **ring magnet** and **breathe underwater**. The preview plays every move; **Try in 2D** and **Try in 3D** play the character as it is, saved or not, and `Esc` comes back. They play everywhere the others do: the acts, your levels, the endless run, the special stages, the sandbox and the 3D mode, chosen with *Yours* under *Play as* or `Shift+N`.
- For a look of their own: **Make from drawing** makes them a sprite sheet from the game's drawing, in their colours, to paint over in the sprite region editor, or **Choose a picture…** takes any sheet; in 3D, any model of your model pack, by its name in `models.dat`, coloured like them. See [Characters of your own](#characters-of-your-own).

![Chain reaction: a red ball on a button, its green wire to a piston that has lifted a door; a blue ball that went through a sensor's beam, its blue wire to a laser; the beam bent up by a mirror to a target, whose red wires go to a spinning windmill and a cannon firing at a tower of crates](docs/screenshots/chain-reaction.png)

- **Mechanisms** (Gadget tool, `L`, second row): things that send a **signal**, and things that work on one, to build machines that set each other off.
  - A **button** is pressed by whatever rests on it (an object, sand, a ragdoll, Sonic); a **sensor** casts an invisible beam that something crosses; a **target** lights up when a laser reaches it (mirrors can bring one round), and stops the beam; a **timer** is on half of each period.
  - Each one sends on one of **four coloured channels**, red, green, blue or yellow, either while it is on, from the first press for good (*Stays on*), or switched at each press (*Flips*).
  - Lasers, thrusters, cannons, lamps, hooks, the new **piston** and **motors** can work **on a signal** instead of always, on an arrow key or on the beat. A piston put on an object slides it out and back (a plank becomes a door, a lift, a crusher); a motor on a signal turns while it is on.
  - With the Gadget or Link tool out, dashed **wires** of each channel's colour join what sends to what works on it, lit while the signal is on. Example scene *Chain reaction*.

- **Random acts** (Library → Sonic → *Random act*): a new act every time, its ground generated as it goes (hills, pits of every sort, loops, the zone's gimmicks, routes on two levels), always possible to finish. *Edit* opens the last one in the level editor. The **endless run** is made the same way: a new course every run, with a flag where your record is. See [Random acts](#random-acts).
- **A whole tileset for the levels**: NinjaCakes' Green Hill-style tileset is recognised as `zone.png`, its ground built piece by piece along the slopes, with its backdrop, palms and flowers; the **terrain editor** (sprite region editor → Zone → *Terrain…*) does the same for any other. *(No tiles are included.)*
- **Momentum**: holding the way they go, the characters keep their speed over a jump and while rolling.

## What's new in 3.5: zone gimmicks, a zone's sheet and a fuller sprite region editor

![Sonic, drawn by the game, on a bridge of logs that dips under him, a platform swinging on its chain above, a cracked wall to roll through and a rock beyond](docs/screenshots/zone-gimmicks.png)

- **Zone gimmicks**, in Meadow's acts and in the level editor (*Gimmick*): **bridges** of logs that dip under the character, **platforms swinging** on chains that carry the character along, **ledges that crumble** a moment after they are stood on, **walls** broken by rolling into them, **logs with spikes** going round them, and **rocks**. The endless run has nothing loose that tumbles about any more: walls to roll through instead of crates.
- **The zone's sheet**: the ground of the acts and of your levels (grass along the top, the ground repeated all over), the ledges in the air and every gimmick can be drawn from a sheet of tiles (`zone.png`), laid out in the sprite region editor's new **Zone** tab. The Green Hill Zone objects sheet from The Spriters Resource is recognised as it is. See [The zone's sheet](#the-zones-sheet).
- **New animations** a character's sheet can have, which the game plays: flat out, falling, landing, balancing at the edge of a drop (facing it), catching a bubble, drowning, turning super and the victory pose past the goal.

![The sprite region editor on Tails as the game draws him: his orange chosen in the colour list and turned blue in the colour picker, every picture of the sheet and the walk playing beside it in his new colours](docs/screenshots/sprite-colours.png)

- **The sheet generator** (*Generate…*) makes a sheet the way fans lay theirs out, from the game's drawing of a character or from the pictures its sheet uses, with its regions: ready to play, or to paint over.
- **Paint** (`P`) touches the sheet up (pencil, eraser, fill, eyedropper, a colour picker); **Colours** changes a character's colours without touching the sheet, with **Super colours** of their own.
- **Grid** (`R`) cuts pictures laid out in rows and columns, **Import…** brings in pictures and animated GIFs, **GIF** (`E`) keeps an animation as one.
- Each animation **turns** with the ground smoothly, by 45° as on the Mega Drive, or not at all, and can have pieces drawn **in front** of the character as well as behind.

See [Editing the regions](#editing-the-regions). *(The pictures are the game's own drawings and shapes: no sprites from the games are included.)*

## What's new in 3.4: any sheet, in the sprite region editor

![The sprite region editor on a home-made sheet new to the game: its background picked and cut out over a checkerboard, the walk animation's six pictures added in one go and numbered, the third one chosen with its centre and body shown, the animation playing at 10 pictures a second over the picture before](docs/screenshots/sprite-regions.png)

The sprite region editor goes further: **any picture can be a character's sheet**, not only the ones the game knows.

- **Open a sheet…** makes any PNG, WebP, GIF, BMP or JPEG a character's sheet. A sheet new to the game opens empty: click its background with the eyedropper (*Pick*) and it is cut out, over a checkerboard. Its sprites are then found by themselves, and **Shift-drag** adds every sprite in a box, row by row.
- **Each animation has a pace**: the games' own, following the character's speed, or 4 to 30 pictures a second. It can **play once** and stop on its last picture, and each picture can be **held longer** or **mirrored**.
- **Several pictures at once**: choose them with Shift- or Ctrl-click (or `Ctrl+A`), then move, fit, mirror or delete them together. *Same centre* lines them up, and copy / paste takes pictures from one animation to another.
- **Try** (`T`) plays the character as edited, saved or not, on a test track with every pose to try, and `Esc` comes back to the editor.
- **Loop points** (3.4.1): *Loop here* (`L`) makes the pictures before the selected one an opening, played once each time the character starts the move, and the animation loops from there.
- **Repeated runs** (3.4.2): Shift-click a run of pictures and *Repeat* plays it 2 to 16 times before the animation goes on, as many runs as an animation needs (like the "Loop ×8" marks on sheets).

See [Editing the regions](#editing-the-regions). *(The sheet in the picture is a little figure drawn for it: no sprites from the games are included.)*

## What's new in 3.3: the sprite region editor

Your sprite sheets can now be fixed up in the program: **Edit sprite regions…** in the settings opens a character's sheet, and for each animation (standing, walking, the spin dash, Tails' flight, Amy's hammer, Sonic.exe's teleport…) you choose its pictures on the sheet and where the character stands in them. Draw, move and resize the boxes, **double-click a sprite** to add it, drag the character's centre with its body and the ground shown around it, or let *Fit* tighten a box around its sprite; the animation plays beside it, over the picture before if you like, to line them up. What you save goes beside the sheet as `<character>.regions.json`, and the game draws from it at once. See [Editing the regions](#editing-the-regions).

## What's new in 3.2: Halloween

![Halloween Night: in a dark graveyard lit by a jack-o'-lantern and the moon, Sonic.exe, red-eyed, is right behind Sonic](docs/screenshots/halloween.png)

### Halloween Night

A new act after Harbour in Library → Sonic: a graveyard at night, gravestones to jump and jack-o'-lanterns that light the dark, with its own slow, eerie song. **Sonic.exe is hunting you.** A few seconds in, broken static flickers over the screen and he appears behind you, flying after you through everything, a little slower than a run, and faster as time goes on. Stop and he catches you: he laughs, you lose your rings (or a life), then he vanishes and comes back from behind. Get too far ahead and he closes in again. Invincible or super, he cannot touch you. Reach the goal to be rid of him.

In the level editor, *Pumpkin* places jack-o'-lanterns and *Exe* sets him on the player in your own levels.

### Play as Sonic.exe

![Sonic.exe, drawn with shapes, lunging out of a teleport, broken static left where he vanished](docs/screenshots/sonic-exe.png)

A fifth character (`Shift+N`, or *Exe* under *Play as* in Library → Sonic): he runs, rolls and spin-dashes like Sonic; **jump again in the air** and he vanishes in a burst of static and reappears a little further on — once a jump, and never through a wall. He is drawn with shapes (dark blue, black eyes with red pupils, bleeding), or from **a Sonic.exe sprite sheet** in the style of Sonic 1 (691 × 677), kept as `exe.png` in the Sonic folder: it also gives the one who hunts you his arms-out run and his laugh.

Also: DeltaConduit's Amy sheet in the style of Sonic 1 is recognised as Amy's.

## What's new in 3.1

![Harbour Act 1: Sonic under water between two piers, a fish leaping out of the sea beside him and a gull overhead](docs/screenshots/harbour.png)

### Play in the browser

Gravity Engine now runs in a web page: **[elimanee.github.io/gravity-engine](https://elimanee.github.io/gravity-engine/)** (built and published by the *Web version* workflow whenever `master` changes). It is the same program compiled to WebAssembly: the sandbox, the tools, the challenges, Sonic's acts, the endless run and the level editor all work, and your settings, levels, challenges and best runs are kept in the browser's storage. What needs files or the network on your computer — opening images, music, scenes or skins, the button and logo fetchers, screenshots and GIF recording, your own sprite sheets — says *That needs the desktop version*.

### Harbour zone

![The flooded tunnel of Harbour Act 2: Sonic under water between two puffers, a vent letting out a bubble](docs/screenshots/harbour-tunnel.png)

Three new acts after Meadow, over the sea, in Library → Sonic:

- **Harbour Act 1** — along the docks: fall into the sea between the piers and jump out again; **fish** leap out of the water and **gulls** hover, cry out and swoop down at you.
- **Harbour Act 2** — a flooded tunnel under the docks. Under water, **air runs out**: chimes after 5, 10 and 15 seconds, then a countdown over your head (5… 0) with its music, and you drown at the end. **Vents** on the floor let out big bubbles: touch one to breathe. **Puffers** float about and bristle with spikes now and then — they hurt even when you are curled up, so wait for the spikes to go in. (Tails and Knuckles can take the deck above instead.)
- **Harbour Act 3** — the **anchor crane**: a flying crane with an anchor swinging under it, which now and then slams the anchor down and sends shock waves along the pier to jump over. Hit the cab, not the anchor.

After losing a life you are safe for a moment, so nothing waiting at the star post takes the next one straight away.

### Special stages and the chaos emeralds

![A special stage: Sonic runs on a purple and pink checkered globe towards rows of blue spheres and a ring](docs/screenshots/special-stage.png)

Reach the goal with **50 rings or more** and a **giant ring** opens above the signpost: after the tally it takes you to a **special stage**, after the Blue Spheres of Sonic 3. Sonic runs on a checkered globe, faster and faster; `←` `→` turn at the next crossing, `Space` jumps.

- **Blue spheres** turn red once you have run over them; catch every one to win the stage's **chaos emerald**.
- Touching a **red sphere** ends the stage (jump over them). **Rings** count up (all of them: *Perfect*), **bumpers** send you running backwards (`↑` to run forward again) and **springs** throw you far ahead.

There are seven stages, one per emerald, laid out the same every time; each act's goal leads to the next emerald you have not found. The emeralds you have are shown at the top of Library → Sonic and kept in your settings.

### Super Sonic

![Super Sonic, golden and sparkling, at the start of Meadow Act 1 with 60 rings](docs/screenshots/super-sonic.png)

With all seven emeralds and **50 rings**, **jump again in the air** to turn super — any character: golden (sprite sheets too), faster, jumping higher and unhurt by badniks, spikes and the bosses, with Super Sonic's own song. It uses up a ring every second and ends when they run out (or at the goal). Pits and drowning still count.

### Music

Sonic's mode has music, **made by the program** (no sound from the games): a chiptune song for each zone (Meadow, Harbour, and the endless run's Twilight, Snowfield, Lagoon and Storm), the boss's, invincibility's, Super Sonic's and the special stages', and jingles for an act cleared, a 1-up, Game Over, an emerald and the drowning countdown. *Sonic's music* and *Music volume* in the settings' audio section turn it off or down, and it keeps quiet while your own music plays.

### Level editor

The editor's *Badnik* button places every badnik (click it again for the next one: crawler, flyer, crab, fish, gull, puffer), *Boss* again switches between the bomber and the anchor crane, and *Vent* puts an air vent on the sea floor (turn the water on to make an underwater level).

## What's new in 3.0

![Sonic hurt in Meadow Act 1: his rings fly out in a circle between two badniks](docs/screenshots/act.png)

Gravity Engine 3.0 is also a Sonic game: Sonic and his friends play in the sandbox with the physics of the Mega Drive games, through acts with badniks and a boss, an endless run and levels you make yourself. Everything is drawn with shapes; no graphics or sounds from the games are included, but you can give them **your own sprite sheets** (see below).

### Playable Sonic

![Sonic running upside down round a loop, collecting rings](docs/screenshots/sonic-loop.png)

- **`Shift+O`** (or *Sonic* in the settings) — Sonic joins the scene and is played with the keyboard or a controller: `←` `→` run, `↓` crouches or rolls, `Space` jumps (hold for higher), `↓` + `Space` charges a spin dash, `↑` looks up. He moves the way he does in the Mega Drive games, after the [Sonic Physics Guide](https://info.sonicretro.org/Sonic_Physics_Guide): acceleration, braking and friction, slopes that slow him down or speed him up, floor sensors that follow walls and ceilings (he runs round loops), slipping off when too slow, rolling, variable jump height, air drag, and slower physics underwater. One thing is changed so the **momentum** carries: holding the way he goes, he keeps his speed over a jump (the air drag only slows him when you let go) and while rolling, and Amy swings her hammer on the run instead of stopping.
- He pushes objects (curled up, he bowls them over and smashes breakable ones), stands and rides on them, weighs down seesaws, bounces off bouncy surfaces like springs, slides on ice, is launched by conveyors like dash panels, is blown away by bombs and can be picked up and thrown with the Spring tool. The camera follows him in a big world. `Shift+Space` pauses while he is around.
- **Rings** to collect, with a counter; example scene *Sonic loop* (a loop, a spring, a ramp and crates). Sonic and the rings are saved in scene files.
- **Infinite world** (*World size* → `∞` in the settings) — a floor that goes on forever, no walls or ceiling: travel with the middle mouse button, or let the camera follow Sonic. Everything is quietly moved back towards the middle as you go, so it never loses precision.

### Sonic's game mode

**Library → Sonic** (`E`) holds three acts: *Meadow Act 1* (badniks and spikes), *Act 2* (platforms over pits, flyers and crabs) and *Act 3*, where the boss waits.

- **Badniks** — a crawler, a flyer that shoots at Sonic and a crab that lobs shots; jump on them or roll into them (100, 200, 500, 1000… points for each one in a row without landing).
- **Item monitors** to smash: 10 rings, a shield, invincibility, speed shoes and an extra life. **Spikes**, bottomless **pits** and the **boss**, who flies over his arena and takes eight hits (the view locks on the arena until he is beaten).
- Hit while holding rings, Sonic loses them in a circle and has a moment to catch some back; hit without rings, he loses a life. 100 rings make an extra life. **Star posts** are checkpoints.
- **Score, time, rings and lives** on screen; the **goal signpost** spins to end the act, then the tally counts the time and ring bonuses and the next act starts (`Space` / `Enter` / the controller's A). Three lives, then *Game Over*.

### Tails, Knuckles and Amy

![Tails flying, Knuckles gliding and Amy swinging her hammer](docs/screenshots/characters.png)

`Shift+N` (or the controller's Select, or *Play as* in the library's Sonic tab) changes who plays:

| | |
|---|---|
| **Sonic** | ↓ + Space spin dash |
| **Tails** | Space again in the air: fly; tap Space to flap; tired after 8 s |
| **Knuckles** | jumps lower; Space again in the air: glide (hold), faster and faster; into a wall: climb ↑ ↓, over the top, or jump off; slides on landing |
| **Amy** | `X` (controller X / □): hammer; Space again in the air: hammer spin; both destroy badniks and break monitors |
| **Sonic.exe** | runs like Sonic; Space again in the air: teleport forward (once a jump) |

While someone plays, `X` is the action button (the Winamp player is on `X` otherwise). The controller's A, B and Y jump.

### The studio

![The studio](docs/screenshots/studio.png)

The character editor, the sprite region editor and the Sonic game's sounds are a program of their own, **the studio** (`gravity_studio`, `gravity_studio.exe` on Windows), shipped beside the game. It opens on a page with the three: **Characters** (`C`), **Sprite regions** (`R`), or straight onto a sheet with the buttons under it (Sonic, Tails, Knuckles, Amy, Exe, the zone), and **Sounds** (`S`). Closing one comes back to that page; `Esc` there quits.

- What it makes is kept where the game finds it (`~/.config/gravity_engine/`: `characters/`, the sheets and their regions in `sonic/`, the sounds in `sonic/sounds/`). It never changes the game's settings, but for **Use in game** in the character editor, which makes the game play as that character from then on.
- In the game, Library → Sonic → *Characters* and *Edit sprite regions…* in the settings open the studio. When it is closed, the game reads the characters, the sheets and the sounds again, so what was made there plays at once.
- *Try in 2D*, *Try in 3D* and the region editor's *Try* work in the studio as in the game.
- From the command line: `gravity_studio --characters`, `gravity_studio --sprite-regions[=WHO]` (`sonic`, `tails`, `knuckles`, `amy`, `exe`, `zone`, or `custom:NAME`), or `gravity_studio --sounds`. The game's own `--characters`, `--sprite-regions` and `--sounds` open the studio too.
- Without the studio beside it (and in the web version, which cannot open programs), the game opens the editors itself, as before.

### Characters of your own

![The character editor](docs/screenshots/character-editor.png)

**Characters** in the studio (or `gravity_studio --characters`) opens the character editor over the whole window. *New character* starts one; your characters are listed on the left (they are kept in `~/.config/gravity_engine/characters/`, one `.json` each, easy to share).

- **Looks like**: the built-in character it is drawn as (its shape and size, its sprite sheet's layout), and **its colours**: the body, the belly and muzzle, the shoes, picked from the palette (*Base's colours* puts the built-in's back).
- **How they move**: top speed, acceleration, jump, gravity and air control, as multiples of Sonic's (the Sonic Physics Guide's), and whether they roll and spin dash. Two switches more: a **ring magnet** (rings close by fly to them, as with Sonic 3's lightning shield, scattered ones too) and **breathes underwater** (never out of air).
- **Moves**: up to eight blocks, each a move (◀ ▶ to choose), the button it is on (*Jump again*: `Space` in the air; *Action*: `X`, on the ground for the hammer, the throw, the teleport, the peel out and the boost, in the air for the rest; what is held down keeps its button: *Hold X*, *Hold jump*) and its setting. A press tries them in order and uses the first one not used yet in this jump, so two blocks on the same button chain (a double jump, then a homing attack); landing, or hitting something with the homing attack, makes them ready again. ▲ moves a block up; *…'s moves* copies the built-in character's. The moves are a **double jump**, an **air dash**, a **homing attack** (at the nearest badnik or monitor ahead within its reach, else a dash forward), a **stomp** (straight down; landing breaks the badniks on the ground close by, and in 3D knocks things away), a **throw** (something that flies ahead and breaks the first badnik or monitor it meets; in 3D it knocks things over), **fly**, **glide**, **hammer** and **teleport**, and:
  - **Drop dash** (Sonic Mania): press jump again in the air and keep it held; after a moment sparks show it is charged, and landing sends them off rolling (faster still if they were already going that way). Let go and it is gone.
  - **Peel out** (Sonic CD): standing, hold `X`: the legs go round faster and faster (← → turn them round); let go after half a second and they are off running at its speed (a jump drops it).
  - **Insta-shield** (Sonic 3): a flash all round them for a moment, reaching further than they do; what it touches breaks, spiky badniks too, and nothing hurts them through it.
  - **Bounce** (Sonic 3's bubble shield): straight down, and back up off the ground higher than a jump, every move ready again, as often as it is pressed.
  - **Wall jump**: against a wall in the air, a kick off it, up and away (they do not steer for a moment); it can be done again at the next wall, and makes the other moves ready again. Away from walls the press goes to the next block, so a wall jump first and a double jump after work together.
  - **Boost**: hold `X` on the ground or in the air: at least twice their top speed the way they go, breaking badniks and walls that break, falling slowly in the air, for so many seconds. A gauge shows what is left (over their head in 2D, under the rings in 3D); it fills again slowly.
- **Try in 2D** plays the character on the test track (with badniks to try the moves on), **Try in 3D** in the 3D zone, as edited, saved or not; `Esc` comes back to the editor. **Use in game** keeps it and makes the game play as it (*Play as ▶* when the editor is open in the game itself).
- **3D model**: by default the base's model, in their colours. With a model pack (see [3D models](#3d-models)), ◀ ▶ go through the names in its `models.dat`, or type one.
- **Sprite sheet**: the game draws them as their base in their colours. *Make from drawing* makes a sheet of them from that drawing, every animation their moves need included (`custom-<name>.png` in the Sonic folder, with its regions), to play as it is or paint over in the sprite region editor (*Edit regions*); *Choose a picture…* makes any picture their sheet, to lay out there.

### Make your own levels

![The level editor: a start, rows of rings, a ledge, a flyer, a crawler, a crab, a spring, a monitor and a star post](docs/screenshots/level-editor.png)

**Library → Sonic → New level** opens the level editor, in the infinite world. Name the level, then pick what to place in the bar and click (or drag) in the world: the start, rings (drag for a row), the three badniks, monitors (click *Monitor* again for the next item), spikes, star posts, the goal, the boss, springs, ground (drag across), ledges and loops, and the zone's **gimmicks** (click *Gimmick* again for the next): a **bridge** of logs that dips under the character (drag across a gap), a **platform swinging** on its chain (click where it hangs from), a **ledge that crumbles** a moment after it is stood on (and comes back later), a **wall** broken by rolling into it, a **log with spikes** going round it (cross it while they are underneath) and a **rock**; *Erase* takes things away. Things are dropped onto the ground under the pointer. The sandbox tools still work to build the scenery.

*Play* tries the level straight away from its start, *Stop* comes back to the editor. *Save* keeps it in `~/.config/gravity_engine/levels/`: your levels are listed in Library → Sonic after the acts, to play or to edit again (they are ordinary `.gscene` files, so they can be shared).

### Random acts

**Library → Sonic → Random act** makes a new act each time it is played, from a seed: the start, a dozen sections, a star post every few of them and the goal. The ground is **generated as it goes**, not put together from ready-made blocks: flats, slopes, hills and dips of any length and height, drifting up and down towards heights picked at random. Between runs of it comes something chosen at random (never the same as the last few): a **pit** of any width, landing higher, lower or level, or a run of them; a bridge, a swinging platform, stepping stones in the air, a ledge that crumbles, a log with spikes; a cliff with a spring to climb it, a drop, a loop, walls to roll through and rocks, a dip with spikes at the bottom, a dash panel before a long jump; or **two levels**: a spring up to a route of ledges with the monitors on them, over ground below (sometimes with pits) where the badniks are. The badniks and spikes get more numerous towards the goal, and only where there is room for them. Every pit can be jumped or crossed, and the slopes can be run up. With a zone's sheet (see [The zone's sheet](#the-zones-sheet)), the ground and the gimmicks are drawn with its tiles.

Its *Edit* button opens the last random act played in the level editor (named *Random act* and its number): change it if you like, and *Save* keeps it in *My levels*.

### A richer endless run

![The Twilight zone at night: Sonic lit up and rings gleaming](docs/screenshots/endless-twilight.png)

The *Endless run* example (Sonic in the infinite world, on a course made ahead of him by the same generator as the [random acts](#random-acts), **a new one every run**) now goes through **five zones** — Meadow, Twilight (at night: Sonic carries a light, the rings gleam and lanterns mark the edges of the pits), Snowfield (snow), Lagoon (water) and Storm peak (rain and lightning) — each with its own colours and sky, and round again. The further you go, the more **badniks, flyers, crabs and spikes**, with the odd monitor.

One life: at the first one lost (a hit without rings, or a fall into a pit) the run is over and starts again, on a new course. A **flag** on the course marks how far your best run went (*Past your record!* when you get beyond it); the distance, your record and the zone are shown under the counters.

### Controllers

A game controller plays Sonic and his friends (Linux joystick devices and XInput on Windows; no extra library): the left stick or d-pad runs, A / B / Y jump, X is the action button, Select changes character and Start pauses. On Windows, hits and explosions make it rumble.

### Performance

`gravity_engine --benchmark` runs five stress scenes (400 shapes, sand and water, a night storm, ragdolls, Sonic's endless run) at a fixed 60 Hz and prints the frame times and where they go — physics, each part of the drawing, waiting for the screen — then quits without touching your settings. Objects and grains outside the view are no longer drawn, which helps in big and infinite worlds.

### Sonic sprite sheets

*Sonic sprites…* in the settings (or putting a PNG in `~/.config/gravity_engine/sonic/`) makes Sonic use a sprite sheet you provide. Nothing is copied into the program: the sheet stays on your computer. Triangly's Sonic 1 sheet from The Spriters Resource (690 × 1558) is recognised as it is. Any other sheet, for any character, can be laid out in the sprite region editor (see *Editing the regions* below), or for Sonic with a `sheet.json` next to it:

```json
{
  "cell": [66, 66],
  "transparent": [[13, 72, 7], [67, 153, 49]],
  "scale": 1.0,
  "animations": {
    "idle": [[24, 243]],
    "walk": [[24, 334], [94, 334], [164, 334]],
    "run": [[24, 516], [94, 516]],
    "roll": [[24, 607], [94, 607]]
  }
}
```

Each frame is the top-left corner of a `cell`-sized box whose centre is Sonic's centre, facing right; `transparent` lists background colours to cut out and `scale` is sheet pixels per original game pixel. Animations: `idle` (required), `bored`, `walk`, `run`, `full_speed`, `roll` (also the spin dash), `skid`, `push`, `crouch`, `look_up`, `spring`, `fall`, `land`, `balance`, `breathe`, `drown`, `transform`, `victory`; missing ones fall back to what the character did before, then `walk` or `idle`. Frames play at the games' speed (held for 8 − speed frames, 4 − speed curled up) and turn with the ground.

Tails, Knuckles and Amy can have theirs as well, recognised by their size and kept as `tails.png`, `knuckles.png` and `amy.png` / `amy.webp`: the Sonic 3 Tails sheet (1174 × 1820) and the Sonic 3 & Knuckles Knuckles sheet (1131 × 1862) from The Spriters Resource, and for Amy either CartoonsAnimate22's sheet (1274 × 2000, its Sonic Mania style) or DeltaConduit's custom sheet in the style of Sonic 1 (583 × 570; original sprites by Sega and Sonic Team). Sonic.exe's is a sheet in the style of Sonic 1 (691 × 677), kept as `exe.png`. Where each character's centre sits in a picture is worked out from its pixels.

#### The zone's sheet

The levels can be drawn from a sheet too, kept as `zone.png`: the ground of the acts and of your levels, the ledges in the air, the zone's gimmicks (bridges, swinging platforms, crumbling ledges, walls, spiked logs, rocks), and if it has them a backdrop and scenery. Two sheets are recognised as they are (*Sonic sprites…* puts them in place by their size): the Green Hill Zone objects sheet from The Spriters Resource (864 × 707), and NinjaCakes' Green Hill-style tileset (725 × 617). That one is used as a tileset: the ground is built from its 8 × 8 pieces on a grid, column after column as its "main tiles" go side by side (tufts and stretches of tall grass sticking up, the grass into the earth along the ground's top, then its earth down to the bottom), in the sheet's own pixels so they stay square, following the slopes. Its backdrop goes behind the levels by day (its sky, clouds, mountains and islands scrolling at their own pace, the sea shimmering below the horizon and in the pits) and whose palms, sunflowers, totem poles and plants stand here and there on the ground. Any other sheet is laid out in the sprite region editor, under **Zone** (`gravity_studio --sprite-regions=zone`), where its tiles are listed instead of animations:

- `grass`: the ground's top, repeated along it, its cross on the line the character runs on (the blades above it are drawn over the sky); `ground`: what is inside, repeated all over the world, so the pieces of ground meet; `platform`: the ledges in the air, along them (the cross on their top). A box over several of a tileset's pieces drawn apart (8 × 8 pieces a pixel apart, say) is fine: the pieces are joined without the gaps, so the ground has no seams.
- `log` (a bridge's), `post_left` / `post_right` (its ends), `swing`, `chain` and `anchor` (a swinging platform), `ledge` (a crumbling ledge's columns, one picture after the other), `wall` (repeated over the wall), `spike_log` (eight pictures, an eighth of a turn each: the spikes going round the log) and `rock` (made as big as the rock).
- The backdrop, each repeated across: `sky` (above it, its top row's colour), `clouds` (drifting), `hills` and `islands` (its bottom on the horizon), nearer and nearer, scrolling faster and faster; and `sea` below the horizon, its pictures in turn.
- Scenery put along level ground, behind the grass, at the same places every time: `tree`, `sunflower`, `totem` and `plant`, each one or more pictures drawn together, every picture's cross on the point of the ground where it stands.

**Terrain…** (in the Zone tab, where characters have *Generate…*) opens the terrain editor: how a tileset's pieces make the ground. Its columns go side by side in order, each its pieces from the top down: tall grass (two pieces, in one stretch of the columns in so many), a tuft above the top, the top (grass into earth: its top is the ground's top line), the earth (none: a plain colour) and the piece under it, again and again to the bottom; and, for every column, the grass under tall grass where a column has no tuft. Choose a place on the right, then click a piece on the sheet (clicking a piece with none chosen finds its column); the grid of pieces is set below it (their size, the step from one to the next, where it starts). *Copy*, *Remove* and *Move* change the columns, and the ground they make shows at the bottom as you go. *Save* keeps it as `zone.terrain.json`, and the levels are built with it at once; *Game's own* goes back to the terrain the game knows for the sheet. Any tileset can have one; with none, the ground is drawn from the `grass` and `ground` tiles.

Without a zone sheet (or a tile it has no picture for), they are drawn as before. *Try* on the zone plays the test track drawn with the tiles as edited, its gimmicks behind the start (run left). The regions go in `zone.regions.json`.

#### Editing the regions

**Sprite regions** in the studio (or *Edit sprite regions…* in the game's settings, or `gravity_studio --sprite-regions[=CHARACTER]`) opens a character's sheet over the whole window, to change which pictures each animation uses, where the character stands in them, how long each shows and at what pace the animation plays: for a built-in layout that is a little off, or **any sheet at all**. The buttons along the top switch between the characters (one without a sheet asks for a picture) and **Zone**, the zone's tiles (see *The zone's sheet*).

**Any picture as a sheet.** *Open…* (bottom left, under SHEET) makes any picture (PNG, WebP, GIF, BMP or JPEG) the character's sheet: it is kept as a PNG under the character's name (`sheet.png` for Sonic, `tails.png`…), and a sheet the game does not know opens empty. *Pick* (`I`) is an eyedropper: click the sheet's background and that colour is cut out (pick several if it has more; click a swatch to put one back). *Soft edges* cuts them out by closeness, for lossy pictures such as JPEGs, and *Scale* tells how many sheet pixels make one of the game's (2 for sprites drawn twice as big). A checkerboard shows through what is cut out. Once the background is gone, the sheet's sprites are found by themselves: hold Shift to see them.

**The sheet generator.** *Generate…* (`G`, beside *Open…*) makes a sheet the way fans lay theirs out: a banner with the character's name, where its pictures come from and the credits, beside its palette; below it, an animation a row, each picture in its own box on a dark page. Its regions come with it (`<name>.regions.json` beside the PNG), so it works as it is. It is kept with your screenshots (`~/Pictures/gravity_engine/`, else `~/.config/gravity_engine/screenshots/`), and *Use it for … now* makes it the character's sheet at once; *Open…* brings it in later, laid out, wherever it is (the regions beside a picture come with it).

- **The game's drawing**: the character as the game draws it, every animation the game asks of them (Tails' flight, Knuckles' glide and climb, Amy's hammer, Sonic.exe's teleport, chase and laugh…), two pixels to one of the game's. Play it as it is, or paint over its pictures in any paint program, keeping each in its box, to make your own character. Clicking a character with no sheet offers this too.
- **This sheet's pictures, tidied**: only the pictures the character's animations use, each in its own box, with their centres, pace, loops and repeats; handy to share a character, or to start again from a cleaner sheet.

**Pictures from files.** *Import…* (under SHEET) adds pictures to the animation shown: any number of PNG, WebP, BMP or JPEG pictures, or an animated GIF, every frame of it (dropping them on the editor does the same). They go below the sheet, sharing one place for the character, and a GIF's timing sets how long each is held (and the pace of an animation that had none). *Save* then writes the sheet again with them, as a sheet of its own: its regions keep every animation. Draw them at the sheet's size: they are drawn at its *Scale* like the rest.

**Painting on the sheet.** *Paint* (`P`, under SHEET) touches the sheet up where it is: a stray pixel, a background left around a sprite, a sprite changed. Along the bottom of the sheet: *Pencil* and *Eraser* (dragged, a brush 1 to 16 pixels wide: *Size*), *Fill* (a patch of one colour, or a see-through one) and *Pick* (or Alt-click) to take a colour from the sheet; the swatch opens a colour picker, with the sheet's own colours to take one quickly. `Ctrl+Z` undoes a stroke like any change, and *Save* writes the sheet again in place, as a PNG (a WebP or JPEG gives way to it).

**Colours.** *Colours* (under SHEET) changes the character's colours without touching the sheet: its colours are listed along the bottom (those changed first, then the most used by its pictures; click one on the sheet to add it). Choose one and what it becomes in the picker: the sheet, the preview and the game show it at once (a lossy sheet, with *Soft edges*, takes the shades close to it too). *Super* gives the character colours of their own when Super, over the usual ones (none: the game turns them golden, as before); *Put back* gives a colour back its own. They are kept with the regions (`recolour` and `super`), so the sheet stays as it is.

**The animations the game asks for.** Besides standing, walking, running, rolling and the rest, a sheet can have (none of them is needed: without one, the character does what it did before):

- `full_speed`: flat out on the ground, faster than running (dash panels, long slopes, Super), legs a blur.
- `fall`: falling without being curled up (off a ledge, after being hurt); `land`: a moment on touching down from a fall.
- `balance`: standing at the edge of a drop, teetering, facing it.
- `breathe`: catching an air bubble underwater; `drown`: out of air.
- `transform`: turning super; `victory`: standing still past the goal post.

- **The animations** are listed on the left with how many pictures each has (a dot marks those changed, amber until saved); above the sheet, when the game shows the one picked.
- **On the sheet**, its pictures are numbered boxes (`×2` held longer, `↔` mirrored) and the other animations' are faint (point at one to see whose it is, right-click it to go to it).
  - Drag on an empty part of the sheet to draw a new picture: it tightens around the sprite inside. **Double-click a sprite** to add it whole, or **Shift-drag a box** to add every sprite in it, row by row, left to right.
  - Drag a picture to move it, its edges or corners to resize it (the character stays where it is), and the red cross to place the character's centre. The green box is the character's body in the game; its bottom is the ground under the feet.
  - **Choose several pictures** (on the sheet or below the preview): Shift-click chooses a run of them, from the selected one to the one clicked, Ctrl-click one more; `Ctrl+A` all of them. dragging, the arrow keys, *Fit*, *Hold*, *Mirror*, *Duplicate*, *Copy* and *Delete* act on them all.
  - The arrow keys move the pictures by a pixel (Shift: 10); with Ctrl they resize them, with Alt they move their centres.
  - *Fit: feet* (`F`) tightens a picture around its sprite and puts the centre above the feet; *Fit: middle* (`M`) puts it in the middle (curled up, in the air). *Same centre* (`C`) gives the other pictures chosen (or, with one chosen, the whole animation) the same place for the character, measured from the bottom middle of their boxes.
  - *Copy* / *Paste* (`Ctrl+C` / `Ctrl+V`) take pictures from one animation to another (use the walk for the run, then change what differs).
  - **Grid** (`R`, under SHEET) is for pictures laid out in rows and columns: drag a box over them and their columns and rows are counted, the box fitting itself around them (hold Alt to keep it as drawn). Change them with the steppers below the sheet if need be, then *Add* (`Enter`) adds every cell with a sprite in it, row by row, with the character at the same place in each cell, so the animation does not wobble. `Esc` leaves the grid.
  - Wheel: zoom; right-drag: pan; `Home`: back to the animation.
- **On the right**, the animation plays (`Space` pauses it; `←` `→` or `[` `]` step through it; *Onion* shows the picture before faintly, to line them up; **GIF** (`E`) keeps it as an animated GIF with your screenshots, three times as big on a transparent background, at its pace (10 pictures a second for the games' pace), its repeats played out), and its pictures are listed in order: click one to pick it, *← Earlier* / *Later →* reorder them, *Duplicate* (`D`), *Delete* (`Del`). *Body* / *Behind* / *Front* (`B`) switch between the character's pictures and the pieces drawn behind them (Tails' tails, swishing on their own clock) or in front (dust, sparks, a hammer's blur…, playing at the animation's pace, else 12 pictures a second).
  - **Turns**: how the pictures turn with the ground under the character on slopes and loops: *with the ground*, smoothly (as before), *by 45°* as the Mega Drive games drew them, or *never* (a ball, a pose that stays upright).
  - **Pace**: *Game* follows the character's speed as in the Mega Drive games; otherwise a fixed number of pictures a second (4 to 30). **Play once** stops on the last picture instead of looping (a hammer swing, a laugh), starting again whenever the character starts doing it again.
  - **Hold** (`-` / `=`) shows a picture 2 to 8 times as long as the others; **Mirror** (`H`) draws it facing the other way (for a sheet whose sprites face left, or to use one both ways).
  - **Loop here** (`L`) sets the **loop point** on the selected picture: the pictures before it open the animation once (taking off, leaping off a spring…), then it loops from there; `↻` marks it, and the bars under the pictures show the opening (amber) and the loop (green). In the game the opening plays again whenever the character starts doing it again; on the loop point's own picture, *Loop here* goes back to looping the whole animation.
  - **Repeat** plays the run of pictures chosen 2 to 16 times over before the animation goes on, as sheets mark it ("Loop ×8"): an animation can have as many runs as it needs, besides its loop point (Knuckles waiting: tapping his foot eight times, then looking round three times…). A bar along the top of their pictures shows the runs, `↻×8` on the first; choose a picture in a run to change how many times it repeats, or set it back to ×1 to undo it.
- **Try** (`T`) plays the character as edited, saved or not, on a test track with room to stand, look up, crouch and spin dash, a wall to push, a hill, a loop, a badnik, a spring up to a ledge and a high wall to climb; `Esc` comes back to the editor, and afterwards to the scene you had.
- *Undo* / *Redo* (`Ctrl+Z` / `Ctrl+Y`), *Reset this animation*, *Reset all* and *Save* (`Ctrl+S`); `Esc` leaves (press it twice to leave unsaved changes).

What is saved goes beside the sheet as `<character>.regions.json` (`sonic`, `tails`, `knuckles`, `amy` or `exe`), with only what changed, and the game draws from it at once. It belongs to that sheet: one of another size ignores it. Each picture is its box on the sheet (`rect`: x, y, width, height) and the character's centre from the box's top-left (`centre`), maybe mirrored (`flip`) or held longer (`hold`); an animation may have pieces drawn `behind` and in `front`, a `fps`, play `once`, loop back to picture `loop_from` (counted from 0), have `repeats` (runs `from` one picture `to` another played a number of `times`) and `turn` (`"steps"` or `"upright"`; with the ground when left out), and one with no pictures left is one the sheet does not have. For a sheet laid out here, the file also keeps its `background` colours, `soft` and `scale`; colours changed go in `recolour` and `super`, each a list of pairs (the sheet's colour, then what it becomes).

```json
{
  "size": [316, 160],
  "background": [[0, 128, 128]],
  "animations": {
    "idle": {
      "frames": [
        {"rect": [11, 4, 35, 48], "centre": [17, 33]}
      ]
    },
    "walk": {
      "frames": [
        {"rect": [11, 56, 35, 48], "centre": [17, 33], "hold": 2},
        {"rect": [66, 56, 29, 48], "centre": [14, 33], "flip": true}
      ],
      "fps": 10,
      "loop_from": 1,
      "repeats": [{"from": 0, "to": 1, "times": 8}]
    }
  }
}
```

The game mode's objects can come from sheets too, picked the same way (they are recognised by their size and kept beside Sonic's):

- `objects.png`: the Sonic 1 *Common Objects* sheet (712 × 1014): rings, monitors, spikes, star posts, the goal signpost, springs, explosions, the shield, invincibility stars, score numbers and *GAME OVER*;
- `monitors.png`: the Sonic 3 *Monitors* sheet (822 × 813): its monitors when there is no `objects.png`, and the 1-up faces of Tails and Knuckles.

Without them, everything is drawn with shapes.

### Your own sounds

![The studio's Sounds page: the game's 27 sounds in two columns, each with a play button and the file it plays: jump.wav, ring.wav, spring.wav and hurt.wav found by their names, whoosh.wav and my_boom.wav chosen for the dash, the boss hit and the explosion, the skid set to the game's own, the rest the game's own](docs/screenshots/sounds.png)

The Sonic game's sounds (in the acts, your levels, the endless run, the special stages and the 3D mode) can play from WAV files of your own, kept in `~/.config/gravity_engine/sonic/sounds/`. Nothing is copied into the program: the sounds stay on your computer, and without them the game plays its own.

- **Add sounds…** on the studio's Sounds page (*Sonic sounds…* in the game's settings opens it) puts WAV files there, or the WAVs of a zip. Dropping them on the page does the same.
- A file is used for a sound when it is **named after it** (`jump.wav`, `ring.wav`, `spring.wav`, `ring_loss.wav`, `badnik.wav`, `monitor.wav`, `checkpoint.wav`, `signpost.wav`…), or when it is named by its number in **Sonic 1's sound test**, as rips of its sound effects are (`S1_A0.wav` the jump, `S1_B5.wav` a ring…): such a rip plays at once for 26 of the 27 sounds. (Sonic 1 has no spin dash to rev; that one stays the game's own, and its *dash* is the one Sonic 2's spin dash took.)
- **Sounds** in the studio (or `gravity_studio --sounds`) lists the 27, with the file each plays. `▶` listens. A click on what a sound plays opens the list of choices: *Automatic* (by name or number, as above), *The game's own* and each file, with the other sounds that play it; each plays as you click it, and `↑` `↓` go through them (as do the `◀ ▶` beside the name). *Save* keeps the choices in `sounds/sounds.json`, and the game plays them at once.
- 8, 16, 24 and 32-bit and float WAVs at any rate are read, mono or stereo. The web version keeps its own sounds.

![The list of choices for the spin dash's sound: automatic, the game's own and eight files, each with the other sounds that play it; whoosh.wav is chosen](docs/screenshots/sounds-list.png)

## What's new in 2.9

| Night: lamps cast shadows | Storm: lightning sets things on fire |
|---|---|
| ![A street lamp, a swinging lantern and a blue spotlight lighting crates in the rain](docs/screenshots/night-lights.png) | ![Lightning strikes a crate in the rain while a wrecking ball swings](docs/screenshots/storm.png) |

| Planets with their own gravity | Grappling hook |
|---|---|
| ![Three planets orbiting a sun](docs/screenshots/solar-system.png) | ![A box reeled up to a rock by its grappling hook](docs/screenshots/grapple-swing.png) |

- **Planets** — any object can have its own gravity (right-click → *Make it a planet*, or the *Planet gravity* slider and preset in the properties panel): everything nearby falls towards it and can orbit it. Example scene *Solar system*.
- **Weather** (`Shift+H`, or *Weather* in the settings) — **rain** falls as real drops that fill containers and put out fires under the open sky, **snow** settles in drifts (and melts near fire; it is also a new kind of grain for the Pour tool), and a **storm** brings gusts of wind, heavy rain and **lightning** that strikes the highest thing around and sets it on fire, with thunder.
- **Night** (`Shift+T`, darkness in the settings) — the scene goes dark and only light shows it: **lamps** (a new gadget: a bulb all round or a spotlight, in six colours) cast real shadows, and fire, embers, lasers, thrusters, hot objects and lightning glow.
- **Grappling hook** (a new gadget) — put it on an object and hold its arrow key: the hook shoots at the pointer, catches what it hits and reels in; let go to let go. One set to *always* hangs on where it catches, and one fixed in the world is a winch that pulls things in. The knife cuts its rope. Example scene *Grapple swing*.
- Night and weather are saved in scene files; example scene *Night lights*.

## What's new in 2.8

| Lasers and mirrors | Rocket car (← → drive, ↑ thruster, ↓ cannon) |
|---|---|
| ![A laser bent by mirrors through glass, setting wood on fire](docs/screenshots/laser-lab.png) | ![A car driven with the arrows, its thruster and cannon firing](docs/screenshots/rocket-car.png) |

- **Gadget tool** (`L`) — attach a **laser**, **thruster** or **cannon** to any object (or fix it in the world), aimed by dragging. Each one works all the time, while an arrow key is held, or on the music's beat.
- **Lasers** — beams bounce off mirrors (a new *Mirror* property and preset), pass through glass and take its colour, and push and set fire to what they hit.
- **Thrusters** push their object with a jet of flame; fixed in the world they blow like a fan. **Cannons** fire balls, shapes, grains or copies of your last image, with recoil.
- **Driven motors** — a motor can be driven with `←` / `→` (Link tool → Motor → *Drive it with ← →*): build a car and drive it. Example scenes *Laser lab* and *Rocket car*.
- **Three laser challenges** — your lines are mirrors: bend the beam into the target.

![Laser challenge: two mirrors bend the beam around the shelf](docs/screenshots/laser-challenge.png)

## What's new in 2.7

| Fire (Y) | Jelly and cloth (U, Shift+U) |
|---|---|
| ![Fire spreading through a domino run](docs/screenshots/fire.png) | ![Jellies and a flag in the wind](docs/screenshots/jelly-cloth.png) |

- **Fire** (`Y`) — set things alight: fire spreads to whatever touches it (faster upwards), burns ropes through and leaves ash. Ice melts into water, glass cracks, metal glows, and water or poured liquid puts it out. Explosions start fires too.
- **Jelly** (`U`) — squashy, wobbly blobs; press `U` over any image or shape to turn it into jelly.
- **Cloth** (`Shift+U`) — pinned fabric that drapes, flaps in wind zones, tears when pulled too hard, and can be cut with the knife or burnt. Right-click an image → *Hang it as a flag*.
- **Physical player** (`Shift+X`) — the Winamp player becomes a real object: it falls, tumbles, gets blown up and carries things, while all its buttons still work. Grab a title bar to throw it.

![Physical player on a pile of jellies](docs/screenshots/player-physics.png)

## What's new in 2.6

| Playlist and equalizer | Ragdolls and the knife |
|---|---|
| ![Player with equalizer and playlist](docs/screenshots/player-stack.png) | ![Ragdolls](docs/screenshots/ragdolls.png) |

- **Playlist and equalizer** — the classic player gets Winamp's playlist window (reorder, remove, sort, shuffle, repeat; kept between sessions, `.m3u` too) and a working 10-band equalizer with presets, both skinned.
- **Rewind** — hold `←` to play the last 8 seconds backwards, then let go to change what happens.
- **Knife** (`C`) — cut ropes, springs and joints, and slice objects in two.
- **Ragdolls** (`O`) — floppy characters; press `O` over an image to make it the head.

## What's new in 2.5

![Classic player with Audacious skins](docs/screenshots/player.png)

- **Classic player** (`X`) — a Winamp-style window for the music player: transport buttons, time, scrolling title, spectrum, volume and seek bars. Double-click its title bar for double size.
- **Winamp 2 / Audacious skins** — `.wsz` skins and Audacious skin folders (with their `skin.hints` layouts). Installed Audacious skins are found automatically; cycle them in *Settings → Audio → Skin*, or drop a `.wsz` on the window.

## What's new in 2.4

| Challenge editor (Shift+E) | Sand, liquid and beads (K) |
|---|---|
| ![Challenge editor](docs/screenshots/editor.png) | ![Pour tool](docs/screenshots/pour.png) |

- **Challenge editor** — build your own levels: place the ball and the goal, set the ink, test it (you must solve it to save it), and share the `.gchallenge` file. Your levels live in Library → *My challenges*.
- **Ten new challenges** (fifteen in all) and **stars** — ★★★ when you use half the ink or less.
- **Sound effects** — synthesised hits (by size and material), breaking glass, explosions, pops and a win fanfare.
- **Slow motion** — time slows for a moment on shatters, explosions and very hard hits.
- **Camera** — `Ctrl`+wheel or `+` / `-` to zoom, middle-drag to pan, `Home` to fit; worlds up to 3× the window (*World size*).
- **Select tool** (`S`) — box-select, move, copy / paste, duplicate, pin, delete, and **glue** objects into rigid groups.
- **Pour tool** (`K`) — sand that piles up, a liquid that flows, bouncy beads.

![Selection and glue](docs/screenshots/select.png)

## What's new in 2.3

| Challenges (E) | Breakable objects |
|---|---|
| ![Challenge](docs/screenshots/challenge.png) | ![Shattered glass tower](docs/screenshots/shatter.png) |

- **Challenges** — five puzzles: draw lines (with limited ink) so the golden ball reaches the goal. `Space` to release it, `R` to retry.
- **Example scenes** — Newton's cradle, domino run, a car, a wrecking ball, a pool party, magnets, a conveyor factory and a portal loop, all in the library (`E`).
- **Breakable objects** — objects marked *Breakable* (or *Glass*) shatter into real pieces on hard impacts.
- **Particle effects** — sparks, dust, splashes, debris and confetti.
- **Motors** — spinning hinges for wheels, mills and cars (Link tool → Motor).
- **Zone tool** (`Z`) — wind, float and portal areas.
- **Magnets and conveyor surfaces** in the Properties panel.

![Library](docs/screenshots/library.png)

## What's new in 2.2

![Drawings, links and water](docs/screenshots/playground.png)

- **Draw tool** (`0`) — draw with the mouse: a loop becomes a filled shape, a line becomes a plank. Pin drawings to build ramps and courses.
- **Link tool** (`J`) — ropes, springs and hinges between objects, or to the background.
- **Undo / redo** (`Ctrl+Z` / `Ctrl+Y`) for every edit.
- **Object properties** (right-click → *Properties…*, or `I`) — bounce, friction, mass and gravity, with presets (Rubber, Ice, Heavy, Balloon).
- **Water** (`H`) — buoyancy and drag; light objects float, heavy ones sink, and the waves follow the music.
- **GIF recording** (`F11`) — record the scene without the interface.
- **Windows build** on the releases page.

## What's new in 2.0 (remaster)

- **New UI** — floating HUD, a settings drawer that slides in when paused, a tool picker with animated icons, toasts, a “now playing” pill, redesigned menus, help and title screen, bundled [Inter](https://rsms.me/inter/) font.
- **Scenes** — save and reopen whole scenes (`Ctrl+S` / `Ctrl+O`, `.gscene`); images are embedded so scenes can be shared.
- **Persistent settings** — gravity, tool, trails, volume, background… are restored on the next launch.
- **Drag & drop** files onto the window (images, audio, playlists, scenes).
- **Screenshots** (`F12`), **slow motion** (`[` / `]`) and **frame-by-frame stepping** (`.` while paused).
- **Pin objects** in place (right-click → *Pin*); pinned objects can still be dragged around with *Spring*.
- **Swing tool** (`9`) — hold objects by the point you click; they dangle and spin when thrown.
- **Better physics** — frame-rate independent simulation (it used to run faster on high-refresh screens), mass-aware tools, exact colliders for spawned shapes (balls, capsules, rounded boxes, concave stars), a ceiling so *Reverse* gravity no longer loses your objects.
- **New content** — Hexagon and Capsule shapes, random-colour spawning, hold-to-spawn, *Aurora* background, smooth gradient backgrounds.
- **Fixes** — duplicate/resize now work for fetched buttons and spawned shapes, correct animated-GIF disposal, window tracking no longer stalls frames, web fetches run in parallel.

## Features

- **Drop any image** — PNG, JPG, GIF (animated), WebP, BMP, SVG, TIFF, ICO, TGA, QOI…; transparency is used to compute convex-hull colliders
- **Shape spawner** (`N`) — Circle, Box, Triangle, Pentagon, Hexagon, Star, Capsule; pick a colour (or random) and size, click or hold to spawn
- **88×31 button fetcher** (`F`) — 20 random classic web buttons scraped from 8 galleries (animated GIFs supported)
- **Game logo fetcher** (`L`) — 20 random logos from [SteamGridDB](https://www.steamgriddb.com/) (needs an API key, see below)
- **17 tools** — `Tab`, `1`–`9`, `0`, `J`, `Z`, `S`, `K`, `C`, `Y` or `L`:

  | # | Tool | Description |
  |---|------|-------------|
  | 1 | Spring | Grab, carry and throw (no spin) |
  | 2 | Slingshot | Pull back, release to launch |
  | 3 | Pull | Attract everything nearby |
  | 4 | Push | Repel everything nearby |
  | 5 | Vortex | Spin objects around the cursor |
  | 6 | Freeze | Slow objects to a crawl |
  | 7 | Orbit | Make objects circle the cursor |
  | 8 | Bomb | Click to detonate |
  | 9 | Swing | Hold by the clicked point: objects dangle and spin when thrown |
  | 0 | Draw | Draw shapes and planks (`Shift` pins / unpins them) |
  | J | Link | Ropes, springs, hinges, motors and glue between objects, or to the background |
  | Z | Zone | Wind, float and portal areas |
  | S | Select | Select objects (click, `Shift`+click, box), move them, copy / paste, duplicate, pin, delete, glue |
  | K | Pour | Pour sand, liquid or beads; right-drag erases |
  | C | Knife | Cut ropes, springs, joints and cloth; slice objects in two |
  | Y | Fire | Set things on fire, melt ice |
  | L | Gadgets | Lasers, thrusters (or fans), cannons, lamps, grappling hooks and pistons, always on, on an arrow key, on the beat or on a signal; and buttons, sensors, targets and timers that send the signals |

  The tool card (bottom left) holds each tool's settings: radius / strength for area tools (mouse wheel: radius, `Shift`+wheel: strength), thickness, colour and pinning for Draw, the kind of link (and motor speed) for Link, the kind of zone for Zone, the selection commands for Select and the kind of grain for Pour.
- **8 border modes** — `B` to cycle (`Shift+B` backwards):

  | Mode | Description |
  |------|-------------|
  | Walls | Solid walls all around |
  | Loop | Objects wrap left ↔ right |
  | Kill | Objects leaving the sides are deleted |
  | Warp | Objects wrap on all four sides |
  | Bounce | Springy trampolines on the sides |
  | Repulse | Soft force field on every edge |
  | Portal | No floor — every edge is a portal, animated rainbow borders |
  | Open | No walls and no floor: what falls off is gone (pits in Sonic's levels) |
- **7 backgrounds** — `G` to cycle: Dark, Space, Grid, Sunset, Ocean, Aurora, Custom (`Shift+G` picks an image)
- **Water** (`H`) — a pool with buoyancy and drag; level and density in the settings drawer, waves react to splashes and to the music
- **Object properties** — bounce, friction, mass, gravity, planet gravity, breakable, flammable, mirror, magnet and conveyor per object (right-click → *Properties…*, or `I`)
- **Library** (`E`) — example scenes, eighteen challenges (three with a laser) with star ratings, and your own challenges
- **Challenge editor** (`Shift+E`) — make levels and share them as `.gchallenge` files
- **Camera** — zoom (`Ctrl`+wheel, `+` / `-`, `Home` to fit) and pan (middle mouse button); *World size* makes the arena up to 3× the window, or infinite
- **Sound effects and slow motion** — procedural sounds for hits, glass, explosions and wins; a moment of slow motion on big impacts (both can be turned off)
- **Undo / redo** — `Ctrl+Z` / `Ctrl+Y` for every edit
- **Gravity** — presets ZERO / MOON / MARS / EARTH / JUPITER / HEAVY / REVERSE in the HUD, or any value with the slider
- **Window shake** (`W`) — moving the window pushes every body; KDE Wayland via KWin DBus, X11 otherwise
- **Trails** (`T`) — motion-blur ghost trail with length and fade settings
- **Audio visualizer** — `V` cycles a spectrum layer behind the objects (Bars / Wave / Radial); `Shift+V` drops a visualizer *screen* that is a real physics object (throw it, pin it, resize it). Sensitivity and an optional "objects jump on the beat" mode live in the settings drawer
- **Audio player** (`M`) — tracker modules (.mod/.xm/.it/.s3m/…), common formats (.mp3/.flac/.wav/.ogg/…), `.pls` playlists including HTTP radio streams
- **Classic player** (`X`) — Winamp-style window with play / pause / stop / next / previous / seek / volume, a playlist window (shuffle, repeat, reorder, `.m3u` / `.pls`) and a 10-band equalizer, skinned with Winamp 2 `.wsz` or Audacious skins (found automatically in Audacious's skin folders, `~/.config/gravity_engine/skins/`, or dropped on the window). `Shift+X` turns it into a physical object you can throw around
- **Rewind** (hold `←`) — play the last 8 seconds backwards
- **Ragdolls** (`O`) — floppy characters with limited joints (over an image: it becomes the head)
- **Fire and heat** (`Y`) — burning, spreading fire, ash, melting ice, cracking glass; water puts it out
- **Jelly and cloth** (`U` / `Shift+U`) — soft bodies from any image or shape, and fabric that drapes, flaps in the wind and tears
- **Gadgets** (`L`) — lasers that reflect off mirrors and cross glass, thrusters, fans, cannons, lamps and grappling hooks; motors driven with the arrow keys
- **Mechanisms** (`L`) — buttons, sensors, laser targets and timers send signals on four coloured channels; lasers, thrusters, cannons, lamps, hooks, pistons (doors and lifts from any plank) and motors work on them
- **Planets** — objects with their own gravity that others orbit
- **Playable Sonic** (`Shift+O`) — arrows and `Space`, with the physics of the Mega Drive games: loops, rolling, spin dash, rings; **Tails, Knuckles, Amy and Sonic.exe** (`Shift+N`) fly, glide and climb, swing a hammer and teleport
- **Halloween Night** — a graveyard act at night where Sonic.exe hunts you
- **Sonic's game mode** (Library → Sonic) — six acts in two zones (Meadow and Harbour) with badniks, monitors, spikes, pits, water to drown in, star posts, two bosses and the goal signpost; score, time, lives and the end-of-act tally
- **Special stages** — 50 rings at a goal open a giant ring to a Blue Spheres stage; win the seven **chaos emeralds** and turn **super** (any character)
- **Music** — chiptune songs and jingles for Sonic's mode, made by the program
- **Level editor** (Library → Sonic → *New level*) — make Sonic levels, try them and keep them in *My levels*
- **Random acts** (Library → Sonic → *Random act*) — a new act made each time, its ground generated as it goes: hills, slopes, pits of every sort, two levels, the zone's gimmicks; keep the ones you like
- **Endless run** — a new course every run, made as you go, through five zones with more and more badniks, and a flag where your record is
- **Game controllers** — play with a pad (Linux and Windows; it rumbles on Windows)
- **Weather and night** (`Shift+H` / `Shift+T`) — rain, snow and storms with lightning; a night lit by lamps with shadows, fire and lasers
- **Screenshots** (`F12`) and **GIF recording** (`F11`, up to 30 s) of the scene, without the interface
- **Debug overlay** (`D`) — FPS, collider outlines, velocities and details of the object under the cursor
- **In the browser** — the [web version](https://elimanee.github.io/gravity-engine/) runs the same program (without the features that need files or the network)

### 3D models

The 3D mode draws the characters, the badniks, the rings and the springs from a **model pack made for Sonic Robo Blast 2 2.2** if you have one: MD3 models with a `models.dat` listing them. Put the pack's `models.dat` and its `models/` folder in `~/.config/gravity_engine/sonic/` (or both in `…/sonic/models/`), and start the 3D mode. It takes `PLAY/SONIC.md3`, `TAILS`, `KNUCKLES` and `AMY` for the characters, `ENMY/POSS.md3` and `BUZZ` for the badniks, `OBJE/RING.md3`, `SPRY` and `SPRR` for the rings and springs, wherever `models.dat` says they are, each with its picture (`SONIC.png`) and the colour put on through its `_blend` map as SRB2 does. Sonic.exe uses a pack's `EXE_` model if there is one (a model of poses, like 2011X's), else Sonic's in darker colours. The animations are SRB2's (standing, waiting, walking, running, dashing, rolling, the spin dash, springing up, falling, skidding, hurt, Tails' tails). Whatever is missing is built from simple shapes. The models are read from your files only and never shipped with the game.

## Controls

Press **F1** in the app for the full list.

| Key / Input | Action |
|-------------|--------|
| Left-drag | Use the current tool |
| Right-click | Object menu (Resize, Duplicate, Resize all, Properties, Pin, Make it a planet, Make it jelly, Hang it as a flag, Detach links, Delete) |
| `Tab` / `1`–`9`, `0`, `J`, `Z`, `S`, `K`, `C`, `Y`, `L` | Tool picker / select a tool |
| `←` (hold) | Rewind time (`Shift+←` when `←` drives something) |
| `←` `↑` `→` `↓` | Drive motors, work the gadgets set to an arrow (a grappling hook shoots at the pointer) |
| `O` | Drop a ragdoll (over an image: it becomes the head) |
| `Shift+O` | Sonic joins (or leaves): `←` `→` run, `↓` roll, `Space` jump, `↓` + `Space` spin dash, `Shift+Space` pause |
| `Shift+N` / `X` | Next character (Sonic, Tails, Knuckles, Amy, Sonic.exe, then yours) / action button while someone plays (Amy's hammer, your characters' moves on *Action*) |
| `Space` twice | In the air with all seven emeralds and 50 rings: turn super |
| Special stage | `←` `→` turn at the next crossing · `Space` jump · `↑` run forward again after a bumper · `Esc` leave |
| 3D mode | Arrows / `WASD` run (the way the camera looks) · `Space` jump · `Shift` / `X` / `C` action: roll at speed; standing, hold it and tap `Space` to rev a spin dash, let go to dash (Amy, and your characters with a ground move on *Action*, do that move instead) · `Q` / `E` or right-drag turn the camera (right-drag up and down tilts it, the wheel brings it closer) · left-drag grab a thing and throw it · `O` leave the character and fly, or come back · `N` drop a thing · `B` blast · `P` pause · `Esc` back to the library. Controller: stick run · A / B / Y jump · X action · LB / RB or the right stick camera · Start pause · Select back |
| 3D sandbox | `WASD` / arrows fly, `E` / `Q` up and down, `Shift` faster, right-drag look · left-drag grab and throw (flick up: ahead; wheel: nearer, further; `F`: send it off) · click put down the chosen thing · `1` – `9` choose · `+` / `−` size · `X` / `Delete` take away · `N` drop one · `F` fire a ball · `B` blast · `Space` stop time · `G` gravity · `O` the character joins in · `R` start over · `T` next scene · `H` shadows · `P` pause, with all the keys · `Esc` back to the library |
| Controller | Stick or d-pad: run · A / B / Y: jump · X: action · Select: next character · Start: pause |
| `U` / `Shift+U` | Jelly / cloth (over an object: it turns to jelly / is hung as a flag) |
| `E` / `Shift+E` | Library (examples, challenges, Sonic's acts and levels) / challenge editor |
| `Ctrl`+Wheel, `+` / `-`, `Home` | Zoom at the pointer, zoom in / out, fit the world |
| Middle-drag | Pan the view |
| `Ctrl+C` / `Ctrl+V` / `Ctrl+D` / `Ctrl+A` / `Ctrl+G` | Copy / paste / duplicate / select all / glue (Select tool) |
| `Space` / `R` / `Enter` (in a challenge) | Release the ball / retry / next challenge |
| Wheel / `Shift`+Wheel | Tool radius / strength (Draw: thickness; spawn size when the spawner is open) |
| `I` | Properties of the object under the cursor |
| `Ctrl+Z` / `Ctrl+Y` | Undo / redo |
| `A` | Add images |
| `N` | Shape spawner |
| `F` / `Shift+F` | Fetch 88×31 buttons / game logos |
| `Del` | Delete the object under the cursor |
| `R` | Clear all objects |
| `Space` | Pause and open the settings drawer |
| `.` | Step one frame (while paused) |
| `[` / `]` | Slower / faster time |
| `B` / `G` | Next border mode / background |
| `Shift+G` | Background from an image |
| `W` / `T` / `H` | Toggle window shake / trails / water |
| `Shift+H` / `Shift+T` | Next weather (clear, rain, snow, storm) / night |
| `M` / `P` | Load music / play-pause |
| `X` / `Shift+X` | Classic player (Winamp / Audacious skins) / make it a physical object |
| `V` / `Shift+V` | Visualizer behind objects / spawn a visualizer screen |
| `Ctrl+S` / `Ctrl+O` | Save a scene / open a scene or a challenge |
| `F12` / `F11` | Screenshot / start or stop a GIF recording (scene only, without UI) |
| `D` | Debug overlay |
| `F1` | Help |
| `Esc` | Close the top-most panel · in an act, open the library (the act waits; again: back to it) · with nothing open, press it twice to quit |
| `Q` | Quit |

## Download

Linux and Windows builds are attached to each [release](https://github.com/elimanee/gravity-engine/releases). The Linux build runs on distributions with glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 and later) and needs `libopenmpt`: download `gravity_engine-linux-x86_64`, and `gravity_studio-linux-x86_64` beside it for the studio (the game finds it there). On Windows, unzip `gravity_engine-windows-x86_64.zip` and run `gravity_engine.exe`, or `gravity_studio.exe` for the studio (keep the DLLs next to them).

Or play the [web version](https://elimanee.github.io/gravity-engine/) in your browser, with nothing to install.

## Build & Run

Requires Rust (stable) plus a few system libraries. On Debian / Ubuntu:

```bash
sudo apt install pkg-config libopenmpt-dev libasound2-dev libx11-dev libxi-dev \
                 libgl1-mesa-dev libwayland-dev libxkbcommon-dev libgtk-3-dev libdbus-1-dev
cargo run --release                          # the game
cargo run --release --bin gravity_studio     # the studio
```

Command line: `gravity_engine [--no-title] [--benchmark] [FILES…]` — files can be images, audio, playlists, `.gscene` scenes, `.gchallenge` challenges or `.wsz` skins. `--act=N` and `--special-stage=N` go straight into Sonic act N (1–7) or special stage N (1–7), and `--3d=run`, `--3d=zone` and `--3d=sandbox` (`--3d=sandbox:2` for its second scene) into the 3D mode. `gravity_studio [--characters | --sprite-regions[=WHO] | --sounds]` opens the studio on the character editor, on the sprite region editor (`sonic`, `tails`, `knuckles`, `amy`, `exe`, `custom:NAME`, or `zone` for the zone's tiles), or on the game's sounds.

`gravity_engine --benchmark` runs five stress scenes for a few seconds each at a fixed 60 Hz and prints the frame times (average, 95th percentile, worst), the bodies still moving, the time spent waiting for the screen and where each frame's time goes, then quits without saving anything.

`gravity_engine --verify-challenges` plays every built-in challenge with its reference solution (and once without drawing) and reports whether each one is solvable within its ink — handy when designing levels.

On Windows, install libopenmpt with [vcpkg](https://vcpkg.io) (`vcpkg install libopenmpt:x64-windows`), copy its `libopenmpt.lib` to a folder as `openmpt.lib`, set `OPENMPT_LIB_DIR` to that folder and run `cargo build --release`; the DLLs from vcpkg's `installed\x64-windows\bin` must sit next to the executable (or be on `PATH`). `.github/scripts/openmpt-windows.ps1` does all of this in CI.

The web version needs the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`); `web/build.sh` builds it into `web/dist/` with its page and loader, ready to serve from any web server (`python3 -m http.server -d web/dist`). The *Web version* workflow publishes it on GitHub Pages from `master` (the repository's Pages source must be *GitHub Actions*).

For the fastest (but non-portable) binary, build for your own CPU:

```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

## Files & configuration

Everything lives in `~/.config/gravity_engine/` (or `$XDG_CONFIG_HOME/gravity_engine/`, or `%APPDATA%\gravity_engine\` on Windows):

| File | Purpose |
|------|---------|
| `settings.json` | Your preferences, saved on exit (also the acts' best scores and the chaos emeralds found). Set `"show_title": false` to skip the title screen. |
| `scenes/` | Default folder for saved scenes |
| `challenges/` | Challenges made in the editor (`.gchallenge`), listed in Library → *My challenges* |
| `levels/` | Sonic levels made in the level editor (`.gscene`), listed in Library → *Sonic* |
| `characters/` | Your own characters, made in the character editor (one `.json` each: name, look, colours, physics, moves, 3D model) |
| `sonic/` | Your sprite sheets for Sonic, Tails, Knuckles, Amy, Sonic.exe, your own characters (`custom-<name>.png`), the game's objects and the zone (`zone.png`), and the regions edited on them (`<character>.regions.json`, `zone.regions.json`; see *Sonic sprite sheets*); a 3D model pack for the 3D mode (`models.dat` and `models/`; see *3D models*); and the game's sounds from your files (`sounds/`, with the choices made in the studio in `sounds/sounds.json`; see *Your own sounds*) |
| `skins/` | Extra Winamp / Audacious skins (`.wsz` files or folders) for the classic player |
| `sgdb_key` | SteamGridDB API key for the logo fetcher (or set `SGDB_API_KEY`) |

Screenshots and GIFs go to `~/Pictures/gravity_engine/` (or `~/.config/gravity_engine/screenshots/` if you have no Pictures folder).

In the web version, the same files are kept in the browser's local storage for the page.

## Project layout

```
src/
├── main.rs            entry point, window config, CLI
├── storage.rs         the player's files: on disk, or in the browser's storage (web version)
├── dialog.rs          file dialogs (none in the web version)
├── app/               app state and frame loop (input → UI → actions → simulation → render),
│                      building tools, selection, impacts and shattering, fire, jelly and
│                      cloth, gadgets, grappling hooks, weather, night lights, the physical
│                      player, sounds and slow motion, challenge mode, challenge editor and verifier,
│                      Sonic's game, the level editor, the sprite region editor, the character
│                      editor, the endless run and the benchmark
├── camera.rs          zoom / pan and the world ↔ screen mapping
├── config.rs          constants and paths          settings.rs   persisted preferences
├── skin.rs            Winamp 2 / Audacious skins (.wsz, folders, skin.hints)
├── assets.rs          image / GIF / SVG decoding   shapes.rs     procedural shapes
├── scene.rs           .gscene save / load          background.rs animated backgrounds
├── drawing.rs         Draw-tool strokes → shapes   history.rs    undo / redo
├── recorder.rs        GIF recording                net.rs        web fetchers
├── effects.rs         particles                    library/      examples, challenges, acts, levels
├── weather.rs         rain, snow and lightning     lighting.rs   the night's light map and shadows
├── sonic/             Sonic, Tails, Knuckles and Amy: movement after the Sonic Physics Guide, their
│                      moves (kits of blocks), the player's own characters, their drawing with shapes
│                      and from sprite sheets (and the regions edited on them)
├── game/              Sonic's game mode: badniks, monitors, spikes, star posts, the bosses, air and
│                      bubbles, lives and score, and its objects drawn with shapes or from sprite sheets
├── special/           special stages: the globe of spheres, its seven layouts and its drawing
├── three/             the 3D mode: the character's 3D physics, rapier3d, the lit drawing and its
│                      shadows, the endless run, the zone and the sandbox, MD3 model packs and the characters built from shapes
├── gamepad.rs         game controllers (Linux joystick devices, XInput)
├── profile.rs         the benchmark's frame profiler
├── window_tracker.rs  window shake
├── audio/             tracker modules, streams, playlists, the visualizer's analyzer, sound effects,
│                      Sonic's music, the Sonic game's sounds from the player's WAV files, and the
│                      sound output (rodio, or WebAudio in the browser)
├── physics/           world, objects, tools, links, zones, water, grains, soft bodies, gadgets, magnets,
│                      planets, fracture, border modes
└── ui/                theme, widgets, HUD, drawer, tool card, menus, properties panel, overlays, title screen
web/                   the web version's page, its WebAudio / storage plugin and build script
```

`cargo test` runs the unit tests (decoding, shapes, drawings, links, glue, motors, conveyors, magnets, zones, water, grains, snow, jelly, cloth, laser beams, gadgets, planets, rope reeling, weather, night light, Sonic's running, jumping, spin dash, underwater speed and loops, Tails' flight, Knuckles' glide and climb, Amy's hammer, Sonic.exe's teleport and his hunt, finding sprites on a sheet, the regions edited on it, pictures held and animations played once, the poses a sheet draws, badniks, monitors, rings, lives and the bosses, air and bubbles, Super Sonic, the special stages, the acts, the music, sprite sheets, the endless run's zones, the 3D mode (running round loops and up slopes, the spin dash, each character's move, the generated road and zone, MD3 models and their colours), controllers, the profiler, fracture, particles, sound synthesis, sound files (WAVs, zips, found by name or Sonic 1 number), camera, scenes, challenge files, the built-in library, undo, GIF encoding, settings, playlist parsing, scraping…).

`gravity_engine --verify-challenges` (needs a display) checks that every built-in challenge can be solved.

## Usage of AI
this project is mainly developed by ai (totally not with claude )BUT the project will be rewritten at some point in future (if i don't get too lazy)
(might not be GDPR friendly)

## Stack

- [`macroquad`](https://github.com/not-fl3/macroquad) — windowing, rendering, input
- [`rapier2d`](https://rapier.rs/) — 2D rigid body physics
- [`rodio`](https://github.com/RustAudio/rodio) + [`symphonia`](https://github.com/pdeljanov/Symphonia) — audio decoding
- [`openmpt`](https://lib.openmpt.org/) + [`cpal`](https://github.com/RustAudio/cpal) — tracker module playback
- [`resvg`](https://github.com/RazrFalcon/resvg) — SVG rasterization
- [`rfd`](https://github.com/PolyMeilex/rfd) — native file dialogs
- [`image`](https://github.com/image-rs/image) / [`gif`](https://github.com/image-rs/image-gif) — image loading and processing
- [`ureq`](https://github.com/algesten/ureq) — HTTP for the web fetchers and audio streams
- [`serde`](https://serde.rs/) — settings and scene files
- [`x11`](https://github.com/erlepereira/x11-rs) / [`zbus`](https://github.com/dbus2/zbus) / [`windows-sys`](https://github.com/microsoft/windows-rs) — window position tracking (X11 / KDE Wayland / Windows)

The bundled Inter font is © The Inter Project Authors, licensed under the SIL Open Font License 1.1 (`assets/fonts/OFL.txt`).
