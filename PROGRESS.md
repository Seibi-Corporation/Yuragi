# Progress

| # | Batch | State |
|---|---|---|
| 1 | Base, themes, languages, tests, screenshots, gallery | Done |
| 2 | Canvas, shapes, connectors, undo | Done |
| 3 | Save and open, background, full screen | Done |
| 4 | Reusable widgets | Done |
| 5 | Actions: when, if, then | Done |
| 6 | Movement: animations, curves and morph. Large diagrams | Done |
| 7 | Your own animations, and shortcuts that can be changed | Next |
| 8 | Blocks: the actions as pieces that snap together | |
| 9 | Library page, pictures, and files that carry everything | |
| 10 | Editor of widgets: part by part, from an SVG, with movement | |
| 11 | Computing: gates, buses, memory and signals that light the lines | |
| 12 | Studio: a timeline with sound, live or as a video | |
| 13 | UML, and diagrams from code | |
| 14 | Pages, layers, exports and recording | |

## Works today

- A canvas with eight shapes: add, move, resize, color, write, copy, order.
- Connectors that find their own way. Drag a dot to join two shapes, or click it
  to add the next one.
- Guides that line shapes up, zoom, and undo for everything.
- `.yuragi` files. It asks before losing changes, and unsaved work comes back
  after a crash or a power cut.
- Parts that answer: switch, button, slider, lamp and meter. Join a switch to a
  lamp and press Test: it turns on, with nothing to program.
- Actions for the rest: when something happens, only if something is true, then
  another object turns, changes color, appears or disappears.
- Movement: ten ways to come in, with their seconds and their curve. An editor
  bends the curve with two handles, and keeps it with a name.
- Actions that animate an object, or turn it into another one.
- A shape that is carried as something soft: longer when it speeds up, squashed
  when it stops. Copies come out like a drop.
- Everything goes to its place little by little: what moves, what comes in, what
  goes out, undo, zoom, and the colors of the buttons. An interrupted movement
  goes on from where it was.
- Large diagrams: only what is in view is drawn. With 10,000 shapes and 10,000
  connectors, a frame went from 328 to 1.3 ms, and a file opens in 5 ms.
- Your own widgets: select what you drew, save it with a name, and use it again
  in any diagram with a click. A removed one can come back.
- Groups that move as one.
- Eight backgrounds and three patterns for each diagram, and full screen.
- A menu of settings in every screen.
- Three themes: light, dark and high contrast, or the one of the computer.
- English and Mexican Spanish.
- The choices are kept for the next time.
- A start screen with drops that float, meet and part. They rest for who asks
  for less motion.
- Messages that float over the canvas and leave with a swipe or their button.
- Everything can be used with the keyboard alone.

## Keys of the canvas

| Keys | What they do |
|---|---|
| Tab, Enter | Go to a shape, select it. Enter again writes in it |
| Arrows | Move the selection. With Shift, one pixel |
| Ctrl + arrow | Add a connected shape on that side |
| Any letter, or F2 | Write in the selected shape |
| Ctrl + G, Ctrl + Shift + G | Group, ungroup |
| Ctrl + L | Connect the selected shapes |
| Hold Ctrl + A and drag | Carry the shape as something soft |
| Hold Ctrl + D and click | A copy that comes out of the shape |
| Ctrl + D, C, X, V | Duplicate, copy, cut, paste |
| Ctrl + ] and Ctrl + [ | Bring to front, send to back |
| Ctrl + N, O, S | New, open, save. Ctrl + Shift + S saves in another file |
| F5 | Test the diagram, and stop |
| F11 | Full screen |
| Ctrl + Z, Ctrl + Shift + Z | Undo, redo |
| Ctrl + plus, minus, 0, 1 | Zoom in, zoom out, actual size, see everything |
| Alt while dragging | Ignore the guides |
| Space and drag, or the wheel | Move around |

## Plan of the next batches

**Batch 7, your own animations and shortcuts**

- Done: fluid everywhere. A movement that is interrupted goes on from where it was and
  with its speed, nothing jumps, and it looks the same at 60, 120 or 144 Hz.
- A short language that reads as what happens: `at 30%: width 130%, height 80%,
  turn 5, curve soft`. It can also be made with fields and points, and both ways
  always say the same.
- A panel with the animations: a preview that plays while they are edited, the
  ones of Yuragi to copy and change, and the ones of the person, with a name.
- Errors say the line and how to fix it, and the last good one keeps playing.
- Which animation answers to each gesture: carry, copy, appear, delete, land.
- Every shortcut in a list with search. A person presses the new keys, and
  Yuragi says if they are taken. Back to the first ones at any time.
- The choices of a list do not change place when another one is picked.

**Batch 8, blocks**

- A wide panel on the right with pieces that snap together, like bricks: events,
  conditions, waits, repeats, and effects as move, turn on, change color, animate
  with a curve, and morph.
- They replace the lists of the actions, and old files keep working.
- Every piece can also be placed and moved with the keyboard.

**Batch 9, library and files**

- A page for the widgets: large pictures, search, groups, rename, and a preview
  that moves.
- Pictures: paste, drop or choose them, and copy them between diagrams.
- `.yuragi` carries the drawing with its pictures, animations, curves and
  blocks. `.yuragilib` carries widgets, to share them.

**Batch 10, editor of widgets**

- A table of its own to draw a widget part by part: shapes that are joined, cut
  and grouped, and points and curves that are pulled.
- An SVG comes in as parts, each one with its name.
- Each part has its own movement, or all move together, with an order and a
  small delay between them.
- Pins on the edges, in or out, where the connectors arrive.
- States, as off and on: a person draws each one, and Yuragi moves between them.
- What a widget asks for when it is used, as its color, its words or its speed.

**Batch 11, computing**

What Logisim, Digital and CircuitVerse have, drawn again for Yuragi, and all of
it works. A pin and a line light up when a signal goes through them; the value
shows in words too, and not only in color.

- Signals: a pulse while it is pressed, on until it is pressed again, a constant,
  a clock, and waves: square, sine, triangle, saw and one drawn by hand.
- Lines: one bit or a bus with its width, splitter, tunnel, pull up and pull
  down, probe, power and ground. A floating line and a conflict are told apart.
- Gates: NOT, buffer, AND, OR, NAND, NOR, XOR, XNOR, parity, with 2 to 32
  inputs. Buffers with three states and with hysteresis, and a transceiver.
- Choosers: multiplexer, demultiplexer, decoder, encoder, with priority.
- Arithmetic: half and full adder, adder, subtractor, multiplier, divider,
  comparator, shifter, negator, bit extender, and an ALU.
- Memory: latch SR and D, flip-flops D, T, JK and SR, register, bank of
  registers, shift register, counter, RAM, ROM, FIFO and stack.
- Computer: CPU, cores, cache, control unit, program counter, decoder of
  instructions, buses of data, address and control, DMA, interruptions, timer,
  GPU, disk, SSD, network card, motherboard and ports.
- Input and output: buttons, DIP switch, keyboard, LED, RGB, bar, 7 segments,
  matrix of LED, screen of text, buzzer, UART, SPI and I2C.
- Electric: transistor, transmission gate, relay, resistor, capacitor, diode.
- Tools: truth table, diagram of times, one step at a time, speed of the clock,
  and a circuit of a person used as a part in another.
- The usual shapes of the gates and the rectangular ones, to choose.

**Batch 12, studio**

- How it is arranged: editors on the left; on the right the canvas, of 16:9 and
  55 % of the width, with its controls below. Full screen leaves the canvas.
- Three editors in tabs: rig, with the code; model, with the tools and what is
  drawn; and assets, with the frames, the bar to drag, the wave and the tracks.
- Paste knows if what comes is a drawing or code.

- One animation, two uses: live, where it answers to the person who presents, or
  as a video, which plays on its own and is exported with its sound.
- A track for each object: a bar says when it appears and when it leaves, and
  its edges are dragged.
- Animations as pieces on the track: fade in, blink, fade out, and the rest.
  They are dragged, stretched and copied.
- Sound: a file or the voice, drawn as a wave, to place the movement on it.
- A curve for each property, as opacity, size, place, turn and color, with
  points and the editor of curves of batch 6.
- A bar with two handles to look closer at a stretch, and a line for the moment.
- A panel of code on the left, tied to the same pieces of batches 8 and 13.
- Everything also with the keyboard: jump between points, move them by a frame.

## Plan of the advanced options

What people use draw.io for beyond boxes and arrows, taken from its menus and
written again from zero for Yuragi.

**Batch 13, UML and code**

- Shapes: class with attributes and methods, interface, actor, use case,
  package, note, lifeline, state, and database table.
- Ends of a connector: inheritance, composition, aggregation, one and many.
  Dashed and curved lines, and words on them.
- Actions written as short code, besides the panel.
- A diagram from text, seen while it is written: Mermaid, PlantUML, SQL
  (`CREATE TABLE`), CSV, and a plain list with indents. All of it works offline.
- Automatic layouts: flow, tree, radial, organic and circle.

**Batch 14, order and exports**

- Pages, layers, groups and locks.
- Align, distribute, find and replace, copy a style.
- Export to PNG, SVG, PDF, an animated GIF, and a video of the timeline.
- Record Yuragi in a video while it is used, with sound: which microphone, or
  none, what part of the window, and the quality. A mark shows while it records.

## Not in the first version

Working together online, a mobile app, and opening `.drawio` files.
