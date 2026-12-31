# Progress

| # | Batch | State |
|---|---|---|
| 1 | Base, themes, languages, tests, screenshots, gallery | Done |
| 2 | Canvas, shapes, connectors, undo | Done |
| 3 | Save and open, background, full screen | Done |
| 4 | Reusable widgets | Done |
| 5 | Actions: when, if, then | Done |
| 6 | On-demand animations and their panel | Next |
| 7 | UML, and diagrams from code | |
| 8 | Pages, layers and exports | |
| 9 | Polish, installer, video | |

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

## Plan of the advanced options

What people use draw.io for beyond boxes and arrows, taken from its menus and
written again from zero for Yuragi.

**Batch 7, UML and code**

- Shapes: class with attributes and methods, interface, actor, use case,
  package, note, lifeline, state, and database table.
- Ends of a connector: inheritance, composition, aggregation, one and many.
  Dashed and curved lines, and words on them.
- Actions written as short code, besides the panel.
- A diagram from text, seen while it is written: Mermaid, PlantUML, SQL
  (`CREATE TABLE`), CSV, and a plain list with indents. All of it works offline.
- Automatic layouts: flow, tree, radial, organic and circle.

**Batch 8, order and exports**

- Pages, layers, groups and locks.
- Align, distribute, find and replace, copy a style.
- Export to PNG, SVG, PDF, and an animated GIF.

## Not in the first version

Working together online, a mobile app, and opening `.drawio` files.
