<p align="center">
  <img src="packaging/icons/umlcraft-256.png" width="128" height="128" alt="UMLCraft icon: two class boxes under a generalization arrow on a blue tile">
</p>

<h1 align="center">UMLCraft</h1>

<p align="center">
  <b>UML modeling; an open-source, clean-room reimplementation of StarUML, rebuilt in pure Rust.</b><br>
  UML, SysML, BPMN, ER, C4 and cloud diagrams, a model explorer, a property editor and real <code>.mdj</code> files,<br>
  in a native app written entirely in Rust. Open source, offline, and yours.
</p>

<p align="center">
  <img alt="100% Rust" src="https://img.shields.io/badge/100%25-Rust-b7410e?style=flat-square&logo=rust">
  <img alt="macOS · Windows · Linux · FreeBSD" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD-native-2f7bf5?style=flat-square">
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3a3a3a?style=flat-square">
  <img alt="Status: early alpha" src="https://img.shields.io/badge/status-early%20alpha-d69e2e?style=flat-square">
  <br>
  <a href="https://github.com/BurkhalterY/umlcraft/actions/workflows/release.yml"><img alt="Release build" src="https://img.shields.io/github/actions/workflow/status/BurkhalterY/umlcraft/release.yml?style=flat-square&label=installers"></a>
  <a href="https://github.com/BurkhalterY/umlcraft/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/BurkhalterY/umlcraft?style=flat-square&include_prereleases&label=download"></a>
</p>

<p align="center">
  <a href="https://github.com/BurkhalterY/umlcraft/releases"><b>Download UMLCraft</b></a> ·
  <a href="https://getartcraft.com/apps">All Crafting Apps</a> ·
  <a href="https://github.com/storytold/craft-anything">Made with Craft Anything</a>
</p>

<br>

<p align="center">
  <img src="docs/images/class-diagram.png" alt="UMLCraft with a library class diagram open: an abstract LibraryItem with Book and DVD subclasses, a Loan with a note, a Member that owns its loans, a Lendable interface and a LoanStatus enumeration; the Loan class is selected and its properties are shown on the right" width="100%">
  <br>
  <sub>A library domain model: inheritance, a composition with multiplicities, an interface shown as a ball, an enumeration and a note,<br>with the Loan class selected in the diagram, the Model Explorer and the property editor.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#everything-in-the-box">Everything in the box</a> ·
  <a href="#mdj-without-compromise">.mdj</a> ·
  <a href="#under-the-hood">Under the hood</a> ·
  <a href="#get-started">Get started</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#the-crafting-apps">Crafting Apps</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>🎛️ Familiar by design</h3>
      Working Diagrams and the Toolbox on the left, the Model Explorer and Editors on the right, the same dark theme and the same shortcuts. If you know StarUML, you already know UMLCraft.
    </td>
    <td width="25%" valign="top">
      <h3>⚡ Native and fast</h3>
      One small binary on egui and OpenGL that starts in a blink. No Electron, no web view, no waiting.
    </td>
    <td width="25%" valign="top">
      <h3>🗂️ Real .mdj files</h3>
      Open and save StarUML projects. Files come back with the same structure and key order, and anything UMLCraft does not edit is written back untouched.
    </td>
    <td width="25%" valign="top">
      <h3>📦 Installs everywhere</h3>
      MSI, DMG, AppImage, deb, rpm and FreeBSD pkg, for x64 and ARM, built on every release by one GitHub workflow.
    </td>
  </tr>
</table>

<br>

## Features

Every screenshot here is the real app, rendered with its <code>--screenshot</code> option from <a href="examples/library.mdj"><code>examples/library.mdj</code></a>.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/class-diagram.png" alt="The library class diagram with the Loan class selected" width="100%">
      <br>
      <sub>Classes, an abstract class, an interface, an enumeration and a note, joined by every kind of line.</sub>
      <h3>Class diagrams</h3>
      Classes, interfaces, enumerations, data types, signals, packages, notes and text, with associations, directed associations, aggregations, compositions, dependencies, generalizations and interface realizations.
      <br><br>
      <b>Type right on the diagram:</b> double-click an attribute and write <code>-id: int[1] = 0</code>, or an operation and write <code>+placeOrder(item: Order, qty: int): boolean</code>. Visibility, types, multiplicities, defaults and parameters are read from what you type.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/usecase-diagram.png" alt="A use case diagram: Member and Librarian actors around a Library System subject with Borrow an item, Check the card and Return an item, and an include arrow" width="100%">
      <br>
      <sub>Actors, a system boundary and use cases, with an «include» relationship.</sub>
      <h3>Use case diagrams</h3>
      Actors, use cases, use case subjects and packages, with associations, generalizations, dependencies, includes and extends. Boundaries stay behind what they contain and carry it along when you move them.
      <br><br>
      Sequence diagrams (lifelines, every kind of message, activations), composite structure diagrams (ports, parts, connectors), statechart diagrams (states, pseudostates, transitions), activity diagrams (actions, control and object nodes, regions, flows), ER diagrams (entities, columns and crow's-foot relationships), communication diagrams (lifelines, connectors, messages), timing diagrams, interaction overview diagrams, flowcharts (all 27 symbols and flows), data flow diagrams, mind maps, C4 diagrams, wireframes (frames and every widget), BPMN diagrams (pools and lanes, every activity, event, gateway and data element, messages, choreographies and conversations), SysML requirement, block definition, internal block and parametric diagrams (requirements and their traces, blocks with their compartments, parts, ports, connectors and item flows, constraint properties and parameters) and AWS, Azure and GCP architecture diagrams (with the icons read from a folder you choose, as they are not bundled) are editable too. Any diagram kind UMLCraft does not know opens, is drawn from its saved shapes, and is saved back exactly as it was.
    </td>
  </tr>
</table>

## Everything in the box

| Area | What you get |
|---|---|
| **Editing** | Rubber-band (by overlap) and Shift selection, Tab to walk the views, moving with snap to grid, dropping boxes into packages and subjects, eight resize handles, auto resize, bend points, rectilinear segments, reconnecting a line by its end, draggable line labels, four line styles, arrow-key nudging, Ctrl+drag to pan; Robustness boundary, entity and control icons; free lines, containment lines, association classes, template bindings, constraints, qualifiers, object diagrams with objects, instances, slots and links, composite structures with ports, parts and connectors, and statecharts with states, pseudostates and transitions |
| **Clipboard** | Cut, copy and paste of views (as new views of the same models) and of model elements (as deep copies), through the system clipboard; copy a diagram as a picture |
| **Typing on the diagram** | `<<stereotype>> +Name`, attributes and operations parsed as you type; Ctrl+Enter adds an attribute (a literal, extension point or slot where that fits), Ctrl+Shift+Enter an operation, Ctrl+Delete removes one, Up/Down walk them; association role names with aggregation, navigability and multiplicity menus; word wrap; buttons that add a sub-class, super-class, interface, associated class, note… with its relationship |
| **Format** | Fonts and sizes, fill, line and text colours (a Color dialog with opacity and a palette), shadow, show/suppress compartments and visibility, stereotype display, align, distribute, size equally, bring to front and send to back, automatic layout in four directions, generated overview, type hierarchy and package structure diagrams, class diagrams from Mermaid code, all from the Format menu, a Styles panel and the original's shortcuts |
| **Model Explorer** | The whole model as a tree in the original's order, quick search, sort by name, stereotype text, expand and collapse all, arrow keys, drag to move elements, right-click to add elements, diagrams, tags, attributes, operations, literals and parameters, drag onto a diagram (relationships come along), Enter to rename in place, a Relationships panel |
| **Editors** | Styles (with text alignment for notes), every property of classes, attributes, operations, parameters, literals, relationships and both association ends, several elements at once, an Element Picker for types and stereotypes, documentation with a Markdown panel and preview, and a Tag Editor (Ctrl+T) |
| **Find and check** | Quick Find (Ctrl+P), Model › Find (Ctrl+F), a Command Palette (Ctrl+Shift+P), Select In Diagram (Ctrl+D), and StarUML's UML and core validation rules with a results panel |
| **Views** | Working Diagrams remembered per file, Next/Previous Diagram, zoom from 10% to 300% around the screen centre, fit to window, a live mini-map, diagram thumbnails, every panel on Ctrl+1 to Ctrl+6 and resizable by dragging its edge, dark and light themes, your own shortcuts in `keymap.json`, Preferences for the grid and the style of new views |
| **History** | Undo and redo for every change, the last 100 kept (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z) |
| **Export** | PNG, JPEG and SVG of one diagram or of every diagram into a folder, drawn off-screen with the original's 10-pixel margin; Print to PDF, one diagram per page in vector shapes with embedded fonts, in any of 50 page sizes; HTML docs of the whole model; XMI 2.1 and model fragments (`.mfj`) in and out; new projects from the UML templates, with the UML Standard Profile |
| **Command line** | `umlcraft model.mdj`, `--diagram <name>`, `--select <name>`, `--screenshot out.png`, `--resave in.mdj out.mdj`, `umlcraft image model.mdj -f png\|jpeg\|svg -s <selector> -o <file>` , `umlcraft pdf model.mdj -z A4 -l landscape -o out.pdf` and `umlcraft html model.mdj -o docs` to export without a window; `umlcraft ejs model.mdj -t template.ejs -s <selector> -o <file>` to generate code or text from EJS templates; `umlcraft exec model.mdj -c <command> -a <arg>` to run commands (including the factory commands that create diagrams, elements and views) and save; `umlcraft mcp [model.mdj]` to let AI tools such as Claude Desktop draw and read diagrams over the Model Context Protocol |

## .mdj without compromise

UMLCraft keeps a project as the very JSON objects the file contains, so it understands what it edits and carries everything else along unchanged:

- Saved files use the same tab indentation, key order and left-out defaults as StarUML, and new ids have the same 14-byte form.
- Files saved by StarUML open and save again with an identical structure; files saved by UMLCraft open in StarUML without errors.
- The rules behind this (field order, defaults, sizes, arrow shapes, colours) are written down with their sources in [`MECHANICS.md`](MECHANICS.md) and checked by the tests.

## Under the hood

| Part | Built with |
|---|---|
| Window, widgets and drawing | [egui](https://github.com/emilk/egui) through eframe, rendered with OpenGL (glow) |
| `.mdj` reading and writing | [serde_json](https://github.com/serde-rs/json) with preserved key order |
| StarUML 1 `.uml` import | [roxmltree](https://github.com/RazrFalcon/roxmltree) |
| File dialogs | [rfd](https://github.com/PolyMeilex/rfd) (GTK on Linux and FreeBSD, native elsewhere) |
| PNG pictures | [image](https://github.com/image-rs/image) |
| Diagram text | the system's Arial, or Liberation Sans, which has the same metrics |

| File | What it does |
|---|---|
| `src/model.rs`, `src/meta.rs` | The project and the `.mdj` element kinds, fields and defaults, and the attributes the Properties editor shows for each kind |
| `src/views.rs`, `src/render.rs`, `src/export.rs` | Laying out and drawing boxes, labels and lines, on screen and into PNG, JPEG and SVG |
| `src/layout.rs`, `src/generate.rs` | Format › Layout (the layered automatic layout) and Tools › Diagram Generator |
| `src/merge.rs` | Tools › Merge Generalizations: the generalizations into a class merged into one rectilinear tree (StarUML's separate extension of that name) |
| `src/mermaid.rs`, `src/mermaid_kinds.rs`, `src/mermaid_sequence.rs` | Tools › Generate Diagram by Mermaid: class, sequence, state, ER, requirement and mind map diagrams and flowcharts from Mermaid code |
| `src/sequence.rs`, `src/communication.rs`, `src/timing.rs`, `src/overview.rs`, `src/flowchart.rs`, `src/notations.rs`, `src/erd.rs`, `src/c4.rs`, `src/wireframe.rs`, `src/aws.rs`, `src/azure.rs`, `src/gcp.rs` | Sequence, communication and timing diagrams, interaction overview diagrams, flowcharts, data flow diagrams and mind maps, ER diagrams, C4 diagrams, wireframes and AWS, Azure and GCP architecture diagrams: their views, layout and drawing |
| `src/cloud.rs` | What the cloud architecture diagrams share: their boxes, the icons read from the Cloud Icon Folder preference (or placeholders), and the Icon Picker |
| `src/bpmn.rs`, `src/bpmn_draw.rs` | BPMN diagrams: the kinds, the tools, containment and the quick edit commands; the layout, shapes, marks, line ends and icons |
| `src/sysml.rs` | SysML requirement, block definition, internal block and parametric diagrams, the viewpoints and the Format › Suppress toggles |
| `src/codegen/` | Tools › Java, C++, C#, C, Python, PHP, TypeScript, JavaScript, Rust, Go, Ruby, Kotlin, Dart, Swift and DDL: one dialog per language that generates source files from the model (`mod.rs`, one file per language) and reverses source folders into it with small tolerant readers (`lex.rs`) |
| `src/html.rs` | File › Export › HTML Docs: one page per element, an SVG and image map per diagram |
| `src/xmi.rs` | File › Export › XMI Export and File › Import › XMI Import (v2.1): the model elements as OMG XMI 2.1, without diagrams, and a small XML reader |
| `src/markdown.rs` | View › Markdown Documentation: the editor with Markdown colours, a GitHub Flavored Markdown preview (pulldown-cmark), and the Markdown reading shared with the HTML docs |
| `src/thumbs.rs` | View › Diagram Thumbnails |
| `src/relview.rs` | View › Relationships: the relationships of the selected element |
| `src/input.rs` | The input dialog (Working Diagrams › Rename) |
| `src/dialogs.rs` | Modal dialogs, the native Information, Alert, Confirmation and error boxes, and the Element List Picker |
| `src/api.rs` | The local HTTP API on port 58321 (diagram list, images, Mermaid generation) |
| `src/mcp.rs` | `umlcraft mcp`: a Model Context Protocol server on stdio for AI tools, through the HTTP API or on a file |
| `src/ejs.rs`, `src/js.rs`, `src/jsregex.rs` | `umlcraft ejs`: EJS templates, the JavaScript subset their code runs in, and its regular expressions |
| `src/exec.rs` | `umlcraft exec`: the commands it runs, with the scriptable factory and engine commands |
| `src/keymap.rs` | The user's `keymap.json`: keystrokes bound to command ids |
| `src/fragment.rs` | File › Import / Export › Fragment: `.mfj` files |
| `src/templates.rs` | File › New From Template: the UML templates |
| `src/picker.rs` | The Element Picker ("Select Element") and the name lookup of type and stereotype fields |
| `src/picture.rs` | Pictures of Image views: files read into data URLs with their natural size, and decoded for drawing |
| `src/pdf.rs`, `src/pdf_font.rs` | Print to PDF: the dialog, its remembered options, and a small PDF writer that draws diagrams as vector shapes with embedded font subsets |
| `src/canvas.rs`, `src/parse.rs`, `src/align.rs`, `src/clipboard.rs`, `src/style.rs`, `src/related.rs`, `src/quickedit.rs` | The diagram canvas, the typed attribute and operation lines, Format › Alignment, cut, copy and paste, view colours, the inline edit's "add related element" buttons, and where its dropdowns and buttons sit around the field |
| `src/colorvars.rs` | StarUML 8's colour variables (`$background`, `$blue9`…) drawn in theme colours, the Convert / Keep Colors question and File › Export › StarUML V7 |
| `src/splitter.rs` | Panel splitters: drag a panel's edge to resize it, or below 10 px to hide it; a hidden side panel's handle to drag or click it back |
| `src/main.rs`, `src/cli.rs`, `src/selector.rs` | Start-up, the window, and the command line (`umlcraft ejs`, `image`, `pdf`, `html`, `exec`, `--help`) with the element selector language |
| `src/window.rs`, `src/fonts.rs` | The application shell (one window per project, start-up order, splash screen, macOS title bar, close prompt) and the diagram font faces (system and user fonts, CJK fallbacks) |
| `src/update.rs` | The update check at launch and from Help › Check for Updates: GitHub's releases (at launch at most once a day, cached in `update-check.json`), and the "Update available" prompt |
| `src/macos.rs` | The files the macOS Finder asks UMLCraft to open (an Apple Event, not command-line arguments) |
| `src/app.rs`, `src/ui.rs`, `src/icons.rs`, `src/prefs.rs`, `src/tags.rs`, `src/palette.rs`, `src/find.rs`, `src/validate.rs` | Project state, undo, open and save, and the panels, menus and icons |
| `src/staruml_v1.rs` | File › Import › StarUML 1 File: reading old `.uml` projects into the current model |
| `src/tests.rs` | Round-trips of StarUML files, editing, saving and keyboard shortcuts |
| `packaging/`, `.github/workflows/release.yml` | Installers for every system and the workflow that builds them |

## Get started

Download an installer from the [releases page](https://github.com/BurkhalterY/umlcraft/releases), or build it yourself with a recent [Rust](https://rustup.rs) toolchain:

```sh
git clone https://github.com/BurkhalterY/umlcraft
cd umlcraft
cargo run --release -- examples/library.mdj
cargo test --release
```

On Linux, install the GTK 3, xkbcommon and OpenGL development packages first (on Debian and Ubuntu: `libgtk-3-dev libxkbcommon-dev libgl1-mesa-dev`).

> [!IMPORTANT]
> **Status:** UMLCraft is in early alpha. Every StarUML diagram kind is editable: UML, ER, flowchart, data flow, mind map, C4, SysML, BPMN, wireframe and AWS, Azure and GCP architecture diagrams. On macOS, double-clicking a `.mdj` file starts UMLCraft but does not open the file yet; use File › Open. Please file issues with your system and a screenshot.

## Downloads

Every release on the [releases page](https://github.com/BurkhalterY/umlcraft/releases) carries these files and a `SHA256SUMS.txt`.

### Windows

| Build | Installer | Portable |
|---|---|---|
| x64 (64-bit Intel/AMD) | `UMLCraft-<ver>-windows-x64.msi` | `UMLCraft-<ver>-windows-x64-portable.zip` |
| arm64 (Snapdragon and other ARM PCs) | `UMLCraft-<ver>-windows-arm64.msi` | `UMLCraft-<ver>-windows-arm64-portable.zip` |

### macOS

| Build | File | Notes |
|---|---|---|
| App, universal (Apple silicon + Intel) | `UMLCraft-<ver>-macos-universal.dmg` | Also as a `.zip`; signed and notarized when the release has the Apple certificates |

### Linux

| Format | x86_64 | aarch64 (ARM64) | Notes |
|---|---|---|---|
| AppImage | `UMLCraft-<ver>-x86_64.AppImage` | `UMLCraft-<ver>-aarch64.AppImage` | Runs anywhere |
| Debian/Ubuntu | `umlcraft_<ver>_amd64.deb` | `umlcraft_<ver>_arm64.deb` | |
| Fedora/RHEL/openSUSE | `umlcraft-<ver>-1.x86_64.rpm` | `umlcraft-<ver>-1.aarch64.rpm` | |
| Tarball | `umlcraft-<ver>-linux-x86_64.tar.gz` | `umlcraft-<ver>-linux-aarch64.tar.gz` | Unpack anywhere |

### FreeBSD

| Build | File |
|---|---|
| x86_64 | `umlcraft-<ver>.pkg` (`pkg add`) and `umlcraft-<ver>-freebsd-x86_64.tar.gz` |

The [release workflow](.github/workflows/release.yml) builds all of them and publishes a new release every night when `main` has changed, so the download is never more than a day behind. The version comes from the [Conventional Commits](https://www.conventionalcommits.org) since the last release: while UMLCraft is 0.x, a breaking change raises the middle number and anything else the last one. Run the workflow from the Actions tab to release right away, or as a dry run to get the installers as artifacts only. Signing turns on when the repository has the secrets `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `KEYCHAIN_PASSWORD`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`, `WINDOWS_CERTIFICATE` and `WINDOWS_CERTIFICATE_PASSWORD`; without them Windows warns about an unknown publisher and macOS asks you to confirm the first start.

## The Crafting Apps

UMLCraft was made with [Craft Anything](https://github.com/storytold/craft-anything), which looks at how a program works and helps rebuild it in Rust. It is a community app in the spirit of the [Crafting Apps](https://getartcraft.com/apps), such as [PhotoCraft](https://github.com/storytold/photocraft), [CADCraft](https://github.com/storytold/cadcraft) and [WordCraft](https://github.com/storytold/wordcraft), and is not made by or affiliated with the ArtCraft team or with StarUML's makers.

## License and credits

UMLCraft is released under the [MIT license](LICENSE).

It is a clean-room reimplementation: StarUML's code was read to learn its rules (the `.mdj` layout, field names and defaults, sizes, arrow shapes, colours and window layout), those rules were written down with their sources in [`MECHANICS.md`](MECHANICS.md), and every file here was written from scratch from that sheet. No StarUML source, icon or logo is included. StarUML is a trademark of its owners and is named here only to describe file compatibility. The icons are simple drawings made for UMLCraft, and diagram text uses the fonts installed on your computer.
