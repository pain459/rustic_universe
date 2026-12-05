use godot::prelude::*;

mod player;

struct OpenWorldExtension;

#[gdextension]
unsafe impl ExtensionLibrary for OpenWorldExtension {}
