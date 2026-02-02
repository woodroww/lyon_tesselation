use bevy::{
    asset::RenderAssetUsages,
    color::palettes::css::{BLACK, DARK_CYAN, WHITE},
    prelude::*,
    render::{
        RenderPlugin,
        mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
        settings::{RenderCreation, WgpuFeatures, WgpuSettings},
    },
    sprite::{Wireframe2dConfig, Wireframe2dPlugin},
    window::WindowResolution,
};
use bevy_prototype_lyon::prelude::{
    tess::{VertexBuffers, geometry_builder::simple_builder},
    *,
};

use bevy_svg::prelude::{Origin, Svg, Svg2d};
use lyon::path::Path;
/// roarsvg is a library to deserialize lyon Paths into SVG
use roarsvg::{LyonWriter, fill, stroke};

fn main() {
    let (width, height) = (750.0, 750.0);
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(width, height),
                        title: "boop".to_string(),
                        resizable: true,
                        position: WindowPosition::At(IVec2::new(800, 0)),
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(WgpuSettings {
                        features: WgpuFeatures::POLYGON_MODE_LINE,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((ShapePlugin, Wireframe2dPlugin::default()))
        .add_plugins(bevy_svg::prelude::SvgPlugin)
        .insert_resource(ClearColor(Color::srgb(0.3, 0.3, 0.6)))
        .insert_resource(CheckSvg(false))
        .insert_resource(Wireframe2dConfig {
            global: false,
            default_color: WHITE.into(),
        })
        .add_systems(Startup, setup)
        .add_systems(Update, svg_loaded.run_if(|check: Res<CheckSvg>| check.0))
        .run();
}

#[derive(Component)]
struct BlacksmithMarker;

fn lyon_hexagon() -> Shape {
    let shape = shapes::RegularPolygon {
        sides: 6,
        feature: shapes::RegularPolygonFeature::Radius(200.0),
        ..shapes::RegularPolygon::default()
    };
    let shape_builder = ShapeBuilder::with(&shape);
    let ready_shape_builder = shape_builder.fill(DARK_CYAN);
    //let ready_shape_builder = ready_shape_builder.stroke((BLACK, 10.0));
    ready_shape_builder.build()
}

fn svg_to_lyon_path(svg: &Svg, origin: &Origin) -> Path {
    let paths_in_svg = &svg.paths;
    let mut builder = lyon::path::Path::builder();
    for path_desc in paths_in_svg {
        let transform = path_desc.abs_transform;
        let transform = transform.post_scale(1.0, -1.0);
        let origin_translation = origin.compute_translation(svg.size);
        let transform = transform.post_translate(origin_translation.x, origin_translation.y);

        for event in &path_desc.segments {
            use tess::path::Event::*;
            match event {
                Begin { at } => {
                    let mut point = usvg::tiny_skia_path::Point::from_xy(at.x, at.y);
                    transform.map_point(&mut point);
                    builder.begin(lyon::geom::Point::new(point.x, point.y));
                }
                Line { from: _, to } => {
                    let mut point = usvg::tiny_skia_path::Point::from_xy(to.x, to.y);
                    transform.map_point(&mut point);
                    builder.line_to(lyon::geom::Point::new(point.x, point.y));
                }
                Quadratic { from: _, ctrl, to } => {
                    let mut point = usvg::tiny_skia_path::Point::from_xy(to.x, to.y);
                    transform.map_point(&mut point);
                    let mut ctrl = usvg::tiny_skia_path::Point::from_xy(ctrl.x, ctrl.y);
                    transform.map_point(&mut ctrl);
                    builder.quadratic_bezier_to(
                        lyon::geom::Point::new(ctrl.x, ctrl.y),
                        lyon::geom::Point::new(point.x, point.y),
                    );
                }
                Cubic {
                    from: _,
                    ctrl1,
                    ctrl2,
                    to,
                } => {
                    let mut to = usvg::tiny_skia_path::Point::from_xy(to.x, to.y);
                    transform.map_point(&mut to);
                    let mut ctrl1 = usvg::tiny_skia_path::Point::from_xy(ctrl1.x, ctrl1.y);
                    transform.map_point(&mut ctrl1);
                    let mut ctrl2 = usvg::tiny_skia_path::Point::from_xy(ctrl2.x, ctrl2.y);
                    transform.map_point(&mut ctrl2);

                    builder.cubic_bezier_to(
                        lyon::geom::Point::new(ctrl1.x, ctrl1.y),
                        lyon::geom::Point::new(ctrl2.x, ctrl2.y),
                        lyon::geom::Point::new(to.x, to.y),
                    );
                }
                End {
                    last: _,
                    first: _,
                    close,
                } => {
                    builder.end(*close);
                }
            }
        }
    }

    builder.build()
}

fn points_from_path(path: &Path) -> Vec<Shape> {
    let mut shapes = vec![];
    let green = Color::srgba(0.2, 0.7, 0.2, 1.0);
    let white = Color::srgba(0.7, 0.7, 0.7, 1.0);
    let red = Color::srgba(0.7, 0.2, 0.2, 1.0);
    let radius = 3.0;
    for event in path.iter() {
        use tess::path::Event::*;
        match event {
            Begin { at } => {
                shapes.push(
                    ShapeBuilder::new()
                        .add(&shapes::Circle {
                            radius,
                            center: Vec2::new(at.x, at.y),
                        })
                        .stroke((green, 1.0))
                        .build(),
                );
            }
            Line { from, to } => {
                dbg!(from);
                dbg!(to);
                shapes.push(
                    ShapeBuilder::new()
                        .add(&shapes::Circle {
                            radius,
                            center: Vec2::new(from.x, from.y),
                        })
                        .fill(white)
                        .build(),
                );
                shapes.push(
                    ShapeBuilder::new()
                        .add(&shapes::Circle {
                            radius,
                            center: Vec2::new(to.x, to.y),
                        })
                        .fill(white)
                        .build(),
                );
                /*

                                let divisions = 10.0;
                                let dx = from.x - to.x;
                                let dy = from.y - to.y;
                                let segmet = Vec2::new(dx / divisions, dy / divisions);
                                let num_steps_x = divisions.round() as i32;

                                for i in 0..num_steps_x {
                                    let x_loc = (i as f32) * segmet.x + segmet.x;
                                    let y_loc = (i as f32) * segmet.y + segmet.y;
                                    shapes.push(
                                        ShapeBuilder::new()
                                            .add(&shapes::Circle {
                                                radius,
                                                center: Vec2::new(x_loc, y_loc),
                                            })
                                            .stroke((red, 1.0))
                                            .build(),
                                    );
                                }
                */
            }
            Quadratic { from, ctrl, to } => {
                info!(
                    "Quadratic from: {:?}, to: {:?}, control: {:?}",
                    from, to, ctrl
                );
                /*
                                shapes.push(
                                    ShapeBuilder::new()
                                        .add(&shapes::Circle {
                                            radius,
                                            center: Vec2::new(from.x, from.y),
                                        })
                                        .stroke((green, 1.0))
                                        .build(),
                                );
                                shapes.push(
                                    ShapeBuilder::new()
                                        .add(&shapes::Circle {
                                            radius,
                                            center: Vec2::new(to.x, to.y),
                                        })
                                        .stroke((green, 1.0))
                                        .build(),
                                );
                */
            }
            Cubic {
                from,
                ctrl1,
                ctrl2,
                to,
            } => {
                info!(
                    "Cubic from: {:?}, to: {:?}, ctrl1: {:?}, ctrl2: {:?}",
                    from, to, ctrl1, ctrl2
                );
                let bezier = lyon::geom::CubicBezierSegment {
                    from,
                    ctrl1,
                    ctrl2,
                    to,
                };
                let tolerance = 10.0;
                let what = bezier.flattened(tolerance);
                let len = bezier.approximate_length(tolerance);
                for point in what {
                    shapes.push(
                        ShapeBuilder::new()
                            .add(&shapes::Circle {
                                radius,
                                center: Vec2::new(point.x, point.y),
                            })
                            .stroke((white, 1.0))
                            .build(),
                    );
                }
                /*
                                shapes.push(
                                    ShapeBuilder::new()
                                        .add(&shapes::Circle {
                                            radius,
                                            center: Vec2::new(from.x, from.y),
                                        })
                                        .stroke((white, 1.0))
                                        .build(),
                                );
                                shapes.push(
                                    ShapeBuilder::new()
                                        .add(&shapes::Circle {
                                            radius,
                                            center: Vec2::new(to.x, to.y),
                                        })
                                        .stroke((green, 1.0))
                                        .build(),
                                );
                */
            }
            End {
                last,
                first: _,
                close: _,
            } => {
                shapes.push(
                    ShapeBuilder::new()
                        .add(&shapes::Circle {
                            radius,
                            center: Vec2::new(last.x, last.y),
                        })
                        .stroke((green, 1.0))
                        .build(),
                );
            }
        }
    }
    shapes
}

// returns an array of shapes::Circle on the points of the mesh
fn points_from_mesh(mesh: &Mesh) -> Option<Vec<Shape>> {
    if let Some(positions) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        && let VertexAttributeValues::Float32x3(vertices) = positions
    {
        println!("vertex count {}", vertices.len());
        for vertex in vertices {
            println!("{:?}", vertex);
        }
        let mut shapes = vec![];
        //let color = Color::srgba(0.7, 0.2, 0.2, 1.0);
        let color = Color::srgba(0.2, 0.7, 0.2, 1.0);
        for vertex in vertices {
            shapes.push(
                ShapeBuilder::new()
                    .add(&shapes::Circle {
                        radius: 3.0,
                        center: Vec2::new(vertex[0], vertex[1]),
                    })
                    //.fill(color)
                    .stroke((color, 1.0))
                    .build(),
            );
        }
        Some(shapes)
    } else {
        warn!("mesh attribute is not Float32x3, no points added");
        None
    }
}

fn tessellate(shape: &Shape) -> Mesh {
    let mut buff = VertexBuffers::new();
    let mut simple = simple_builder(&mut buff);
    //let mut tessellate = lyon::lyon_tessellation::FillTessellator::new();
    let mut tessellate = lyon::lyon_tessellation::StrokeTessellator::new();
    tessellate
        .tessellate_path(
            &shape.path,
            //&lyon::lyon_tessellation::FillOptions::default(),
            &lyon::lyon_tessellation::StrokeOptions::default(),
            &mut simple,
        )
        .expect("Tessellation failed");
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    let vertices: Vec<[f32; 3]> = buff.vertices.iter().map(|p| [p.x, p.y, 0.0]).collect();
    let indicies: Vec<u16> = buff.indices.clone();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.insert_indices(Indices::U16(indicies));
    mesh.compute_smooth_normals();
    mesh
}

fn write_shape_to_svg(shape: &Shape, file_path: &str) {
    let mut writer = LyonWriter::new();

    let fill = match shape.fill {
        Some(lyon_fill) => {
            let color = lyon_fill.color.to_srgba();
            Some(fill(
                roarsvg::Color::new_rgb(
                    (color.red * 255.0) as u8,
                    (color.green * 255.0) as u8,
                    (color.blue * 255.0) as u8,
                ),
                color.alpha,
            ))
        }
        None => None,
    };
    let stroke = match shape.stroke {
        Some(lyon_stroke) => {
            let color = lyon_stroke.color.to_srgba();
            Some(stroke(
                roarsvg::Color::new_rgb(
                    (color.red * 255.0) as u8,
                    (color.green * 255.0) as u8,
                    (color.blue * 255.0) as u8,
                ),
                color.alpha,
                lyon_stroke.options.line_width,
            ))
        }
        None => None,
    };
    writer
        .push(&shape.path, fill, stroke, None)
        .expect("Path 1 should be writable!");
    writer.write(file_path).expect("Writing should not panic!");
}

fn svg_loaded(
    mut commands: Commands,
    mut svg_assets: ResMut<Assets<Svg>>,
    query: Query<(Entity, &Origin, &Svg2d)>,
    mut check: ResMut<CheckSvg>,
) {
    for (_, origin, svg_handle) in query {
        let handle = svg_handle.0.clone();
        if let Some(svg) = svg_assets.get_mut(&handle) {
            let transform: &mut usvg::Transform = &mut svg.paths[0].abs_transform;
            dbg!(&transform);
            //transform.sx *= -1.0;
            dbg!(&transform);
            let lyon_path: Path = svg_to_lyon_path(svg, origin);
            dbg!(&lyon_path);
            let points = points_from_path(&lyon_path);
            for point in points {
                commands.spawn((point, Transform::from_translation(Vec3::new(0., 0., 1.0))));
            }
            check.0 = false;
        }
    }
}

#[derive(Resource)]
struct CheckSvg(pub bool);

fn setup(mut commands: Commands, asset_server: Res<AssetServer>, mut check_svg: ResMut<CheckSvg>) {
    commands.spawn((Camera2d, Msaa::Sample4));

    let svg = asset_server.load("outline.svg");
    //let svg = asset_server.load("hexagon.svg");
    commands.spawn((
        Svg2d(svg),
        Origin::Center, // Origin::TopLeft is the default
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    check_svg.0 = true;

    /*
    let hexagon = lyon_hexagon();
    commands.spawn(hexagon.clone());
    let mesh = tessellate(&hexagon);
    let points = create_mesh_points(&mesh).unwrap();
    for point in points {
        commands.spawn((point, Transform::from_translation(Vec3::new(0., 0., 0.2))));
    }
    write_shape_to_svg(&hexagon, "assets/hexagon.svg");
    */
}

/*
fn load_svg(file_path: &str) {
    let bytes: Vec<u8> = std::fs::read(file_path).unwrap();
    let tree = usvg::Tree::from_data(&bytes, &usvg::Options::default()).unwrap();
    dbg!(tree);
}
*/
