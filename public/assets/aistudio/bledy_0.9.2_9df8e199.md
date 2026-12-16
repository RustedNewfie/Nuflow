luniewsk@M-LVM7DN2RF6 nuflow-epub-optimizer-v0.9.2-src % bash scripts/build-universal.sh

info:

component rust-std is up to date

info:

component rust-std for target x86_64-apple-darwin is up to date

Compiling

nuflow-epub-optimizer v0.9.2 (/Users/luniewsk/VibeProjects/nuflow-epub-optimizer-v0.9.2-src)

error[E0433]

: cannot find `SmallButton` in `egui`

-->

src/main.rs:371:76

|

371

|

...

.add_enabled(!self.busy, egui::SmallButton::new("×"))

|

^^^^^^^^^^^

could not find `SmallButton` in `egui`

|

help

: a struct with a similar name exists

|

371

-

.add_enabled(!self.busy, egui::

SmallButton

::new("×"))

371

+

.add_enabled(!self.busy, egui::

ImageButton

::new("×"))

|

For more information about this error, try `rustc --explain E0433`.

error

: could not compile `nuflow-epub-optimizer` (bin "nuflow-epub-optimizer" test) due to 1 previous error

warning

: unused dependency `html-escape`

-->

Cargo.toml:23:1

|

23

|

html-escape = "0.2"

|

^^^^^^^^^^^^^^^^^^^

|

=

note

: `cargo::unused_dependencies` is set to `warn` by default

help

: consider removing the dependency on `html-escape`

warning

: `nuflow-epub-optimizer` (manifest) generated 1 warning