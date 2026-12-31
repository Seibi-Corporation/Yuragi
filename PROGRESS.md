# Progress

| # | Batch | State |
|---|---|---|
| 1 | Base, themes, languages, tests, screenshots, gallery | Done |
| 2 | Canvas, shapes, connectors, undo | Done |
| 3 | Save and open, background, full screen | Done |
| 4 | Reusable widgets | Done |
| 5 | Actions: when, if, then | Done |
| 6 | Movement: animations, curves and morph | Next |
| 7 | Blocks: the actions as pieces that snap together | |
| 8 | Library page, pictures, and files that carry everything | |
| 9 | Timeline: animations with sound, live or as a video | |
| 10 | UML, and diagrams from code | |
| 11 | Pages, layers, exports and recording | |
| 12 | Polish, installer, video | |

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
| Ctrl + D, C, X, V | Duplicate, copy, cut, paste |
| Ctrl + ] and Ctrl + [ | Bring to front, send to back |
| Ctrl + N, O, S | New, open, save. Ctrl + Shift + S saves in another file |
| F5 | Test the diagram, and stop |
| F11 | Full screen |
| Ctrl + Z, Ctrl + Shift + Z | Undo, redo |
| Ctrl + plus, minus, 0, 1 | Zoom in, zoom out, actual size, see everything |
| Alt while dragging | Ignore the guides |
| Space and drag, or the wheel | Move around |

## Plan of movement, blocks and library

**Batch 6, movement**

- On demand: hold Ctrl + A and drag to stretch like liquid, Ctrl + D and click
  for an animated copy, and more, each in a file of its own.
- An editor of curves with two handles, as in ease in and ease out, with a
  preview, and curves that can be saved with a name.
- Morph: a widget turns into another one.
- Everything rests when the person asks for less motion.

**Batch 7, blocks**

- A wide panel on the right with pieces that snap together, like bricks: events,
  conditions, waits, repeats, and effects as move, turn on, change color, animate
  with a curve, and morph.
- They replace the lists of the actions, and old files keep working.
- Every piece can also be placed and moved with the keyboard.

**Batch 8, library and files**

- A page for the widgets: large pictures, search, groups, rename, and a preview
  that moves.
- Pictures: paste, drop or choose them, and copy them between diagrams.
- `.yuragi` carries the drawing with its pictures, animations, curves and
  blocks. `.yuragilib` carries widgets, to share them.

**Batch 9, timeline**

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
- A panel of code on the left, tied to the same pieces of batches 7 and 10.
- Everything also with the keyboard: jump between points, move them by a frame.

## Plan of the advanced options

What people use draw.io for beyond boxes and arrows, taken from its menus and
written again from zero for Yuragi.

**Batch 10, UML and code**

- Shapes: class with attributes and methods, interface, actor, use case,
  package, note, lifeline, state, and database table.
- Ends of a connector: inheritance, composition, aggregation, one and many.
  Dashed and curved lines, and words on them.
- Actions written as short code, besides the panel.
- A diagram from text, seen while it is written: Mermaid, PlantUML, SQL
  (`CREATE TABLE`), CSV, and a plain list with indents. All of it works offline.
- Automatic layouts: flow, tree, radial, organic and circle.

**Batch 11, order and exports**

- Pages, layers, groups and locks.
- Align, distribute, find and replace, copy a style.
- Export to PNG, SVG, PDF, an animated GIF, and a video of the timeline.
- Record Yuragi in a video while it is used, with sound: which microphone, or
  none, what part of the window, and the quality. A mark shows while it records.

## Not in the first version

Working together online, a mobile app, and opening `.drawio` files.
