# Flux Game Engine

---

## 1. Overview

Flux includes a built-in game engine with 2D and 3D capabilities, using an Entity Component System (ECS) architecture. It targets desktop, mobile, and web platforms.

---

## 2. Architecture

```
┌─────────────────────────────────────────────┐
│                 Game Loop                     │
│  Input → Update → Physics → Render → Audio   │
└─────────────────────────────────────────────┘
         │          │          │         │
    ┌────▼───┐ ┌────▼───┐ ┌───▼──┐ ┌───▼──┐
    │  ECS   │ │Physics │ │Render│ │Audio │
    │ World  │ │ Engine │ │Engine│ │Engine│
    └────────┘ └────────┘ └──────┘ └──────┘
```

---

## 3. Entity Component System

### 3.1 Components

```flux
use flux.game.*

// Components are plain data
struct Position {
    x: Float32
    y: Float32
}

struct Velocity {
    dx: Float32
    dy: Float32
}

struct Sprite {
    texture: Texture
    width: Float32
    height: Float32
}

struct Health {
    current: Int
    max: Int
}

struct Player {}  // Tag component (no data)
struct Enemy {}   // Tag component
```

### 3.2 Entities

```flux
fn spawn_player(world: &mut World) -> Entity {
    return world.spawn()
        .with(Position { x: 100.0, y: 100.0 })
        .with(Velocity { dx: 0.0, dy: 0.0 })
        .with(Sprite { texture: load_texture("player.png"), width: 32.0, height: 32.0 })
        .with(Health { current: 100, max: 100 })
        .with(Player {})
        .build()
}

fn spawn_enemy(world: &mut World, x: Float32, y: Float32) -> Entity {
    return world.spawn()
        .with(Position { x: x, y: y })
        .with(Velocity { dx: -1.0, dy: 0.0 })
        .with(Sprite { texture: load_texture("enemy.png"), width: 24.0, height: 24.0 })
        .with(Health { current: 50, max: 50 })
        .with(Enemy {})
        .build()
}
```

### 3.3 Systems

```flux
// Movement system
fn movement_system(query: Query<(&mut Position, &Velocity)>, dt: Float32) {
    for (pos, vel) in query {
        pos.x += vel.dx * dt
        pos.y += vel.dy * dt
    }
}

// Collision system
fn collision_system(
    players: Query<(&Position, &Sprite), With<Player>>,
    enemies: Query<(&Position, &Sprite, Entity), With<Enemy>>,
    commands: &mut Commands,
) {
    for (player_pos, player_sprite) in players {
        for (enemy_pos, enemy_sprite, enemy_entity) in enemies {
            if check_collision(player_pos, player_sprite, enemy_pos, enemy_sprite) {
                commands.despawn(enemy_entity)
                // Emit event, add score, etc.
            }
        }
    }
}

// Render system
fn render_system(query: Query<(&Position, &Sprite)>, renderer: &mut Renderer) {
    for (pos, sprite) in query {
        renderer.draw_sprite(sprite.texture, pos.x, pos.y, sprite.width, sprite.height)
    }
}
```

---

## 4. Game Loop

```flux
use flux.game.*

fn main() {
    let game = Game.new(GameConfig {
        title: "My Flux Game"
        width: 1280
        height: 720
        vsync: true
        target_fps: 60
    })

    game.add_system(SystemStage.Update, movement_system)
    game.add_system(SystemStage.Update, collision_system)
    game.add_system(SystemStage.Update, input_system)
    game.add_system(SystemStage.Render, render_system)
    game.add_system(SystemStage.Render, ui_render_system)

    game.add_startup_system(fn(world: &mut World) {
        spawn_player(world)
        for i in 0..10 {
            spawn_enemy(world, 400.0 + i as Float32 * 60.0, 200.0)
        }
    })

    game.run()
}
```

---

## 5. Rendering

### 5.1 2D Rendering

```flux
fn render_2d(renderer: &mut Renderer2D) {
    // Shapes
    renderer.draw_rect(x: 100, y: 100, width: 50, height: 50, color: Color.RED)
    renderer.draw_circle(x: 200, y: 200, radius: 30, color: Color.BLUE)
    renderer.draw_line(x1: 0, y1: 0, x2: 100, y2: 100, color: Color.WHITE, width: 2)

    // Sprites
    renderer.draw_sprite(texture, x: 50, y: 50)
    renderer.draw_sprite_rotated(texture, x: 50, y: 50, rotation: 45.0)

    // Text
    renderer.draw_text("Score: 1000", x: 10, y: 10, font: game_font, size: 24)

    // Tilemap
    renderer.draw_tilemap(tilemap, camera.offset)
}
```

### 5.2 3D Rendering

```flux
fn setup_3d_scene(scene: &mut Scene3D) {
    // Camera
    scene.add_camera(Camera3D {
        position: Vec3(0, 5, 10)
        look_at: Vec3.ZERO
        fov: 60.0
    })

    // Lights
    scene.add_light(DirectionalLight {
        direction: Vec3(0.5, -1, 0.5).normalize()
        color: Color.WHITE
        intensity: 1.0
    })

    scene.add_light(PointLight {
        position: Vec3(0, 5, 0)
        color: Color.warm_white()
        intensity: 2.0
        range: 20.0
    })

    // Meshes
    scene.spawn_mesh(Mesh.cube(size: 1.0))
        .position(Vec3(0, 0.5, 0))
        .material(Material.pbr(
            albedo: Color.hex("#8B4513")
            roughness: 0.7
            metallic: 0.0
        ))

    // Skybox
    scene.set_skybox(Skybox.from_hdri("sky.hdr"))
}
```

---

## 6. Physics

```flux
use flux.game.physics.*

// 2D Physics
struct RigidBody2D {
    body_type: BodyType  // Static, Dynamic, Kinematic
    mass: Float32
    friction: Float32
    restitution: Float32  // Bounciness
}

struct Collider2D {
    shape: ColliderShape  // Box, Circle, Polygon, Capsule
}

// Add physics to an entity
world.spawn()
    .with(Position { x: 100.0, y: 100.0 })
    .with(RigidBody2D { body_type: BodyType.Dynamic, mass: 1.0, friction: 0.3, restitution: 0.5 })
    .with(Collider2D { shape: ColliderShape.Circle(radius: 16.0) })
    .build()

// Collision events
fn on_collision(event: CollisionEvent) {
    match event {
        CollisionEvent.Begin(a, b) -> {
            print("Collision between {a} and {b}")
        }
        CollisionEvent.End(a, b) -> {
            print("Separation between {a} and {b}")
        }
    }
}
```

---

## 7. Input Handling

```flux
use flux.game.input.*

fn input_system(input: &Input, query: Query<(&mut Velocity), With<Player>>) {
    for vel in query {
        vel.dx = 0.0
        vel.dy = 0.0

        if input.key_held(Key.Left) or input.key_held(Key.A) {
            vel.dx = -200.0
        }
        if input.key_held(Key.Right) or input.key_held(Key.D) {
            vel.dx = 200.0
        }
        if input.key_pressed(Key.Space) {
            vel.dy = -400.0  // Jump
        }

        // Mouse
        if input.mouse_pressed(MouseButton.Left) {
            let (mx, my) = input.mouse_position()
            shoot_at(mx, my)
        }

        // Gamepad
        if let Some(gamepad) = input.gamepad(0) {
            vel.dx = gamepad.left_stick_x() * 200.0
            vel.dy = gamepad.left_stick_y() * 200.0
        }
    }
}
```

---

## 8. Audio

```flux
use flux.game.audio.*

fn setup_audio(audio: &mut AudioEngine) {
    // Background music
    let music = audio.load("music/theme.ogg")
    audio.play_music(music, volume: 0.5, looping: true)

    // Sound effects
    let jump_sfx = audio.load("sfx/jump.wav")
    let explosion_sfx = audio.load("sfx/explosion.wav")
}

fn play_jump_sound(audio: &AudioEngine) {
    audio.play_sfx(jump_sfx, volume: 0.8)
}

// Spatial audio (3D)
audio.play_spatial(sfx, position: Vec3(10, 0, 5), volume: 1.0, falloff: 10.0)
```

---

## 9. Animation

```flux
use flux.game.animation.*

// Sprite animation
let walk_animation = SpriteAnimation {
    frames: load_spritesheet("player_walk.png", frame_width: 32, frame_height: 32)
    fps: 12
    looping: true
}

// Skeletal animation (3D)
let model = load_model("character.gltf")
let animator = Animator.new(model)
animator.play("idle", blend_time: 0.2)

// Tweening
tween(entity)
    .to(Position { x: 500.0, y: 300.0 })
    .duration(1.0)
    .easing(Easing.EaseInOutCubic)
    .on_complete(fn() { print("Tween done!") })
    .start()
```

---

## 10. Particle System

```flux
use flux.game.particles.*

let fire_emitter = ParticleEmitter {
    position: Vec2(200, 400)
    emission_rate: 100        // Particles per second
    lifetime: 0.5..=1.5       // Random lifetime range
    speed: 50.0..=150.0
    direction: -90.0          // Upward (degrees)
    spread: 30.0              // Cone angle
    start_color: Color.YELLOW
    end_color: Color.RED.with_alpha(0)
    start_size: 8.0
    end_size: 2.0
    gravity: Vec2(0, -50)
    texture: load_texture("particle.png")
}

world.spawn()
    .with(fire_emitter)
    .with(Position { x: 200.0, y: 400.0 })
    .build()
```

---

## 11. Scene Management

```flux
use flux.game.scene.*

enum GameScene {
    MainMenu,
    Playing,
    Paused,
    GameOver,
}

fn main_menu_scene(ctx: &mut SceneContext) {
    ctx.ui(fn() {
        VStack {
            Text("MY GAME").font(.title)
            Button("Play") { ctx.transition(GameScene.Playing) }
            Button("Settings") { ctx.push(SettingsScene) }
            Button("Quit") { ctx.quit() }
        }
    })
}
```

---

## 12. Networking (Multiplayer)

```flux
use flux.game.net.*

// Server
let server = GameServer.new(port: 7777, max_players: 16)

server.on_connect(fn(player: PlayerId) {
    print("Player {player} connected")
    server.send(player, SpawnMessage { ... })
})

server.on_message(fn(player: PlayerId, msg: GameMessage) {
    match msg {
        GameMessage.Move(direction) -> {
            update_player_position(player, direction)
            server.broadcast(PositionUpdate { player: player, ... })
        }
    }
})

// Client
let client = GameClient.connect("localhost:7777")

client.on_message(fn(msg: ServerMessage) {
    match msg {
        ServerMessage.Spawn(data) -> spawn_remote_player(data)
        ServerMessage.Position(data) -> update_remote_position(data)
    }
})

fn send_input(client: &GameClient, direction: Vec2) {
    client.send(GameMessage.Move(direction))
}
```
