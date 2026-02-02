test program to:

take a svg and convert it to a lyon Path
```rust
fn svg_to_lyon_path(svg: &Svg, origin: &Origin) -> Path {}
```

take a Path and make bevy lyon Shapes (little circles) along that path
```rust
fn points_from_path(path: &Path) -> Vec<Shape> {}
```

take a mesh and make bevy lyon Shapes (little circles) at the mesh vertices 
```rust
fn points_from_mesh(mesh: &Mesh) -> Option<Vec<Shape>> {}
```

take a bevy lyon Shape and turn them into a Mesh
```rust
fn tessellate(shape: &Shape) -> Mesh {}
```

take a bevy lyon Shape and save it to a svg file
```rust
fn write_shape_to_svg(shape: &Shape, file_path: &str) {}
```


