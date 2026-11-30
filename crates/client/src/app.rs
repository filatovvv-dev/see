//! Bevy-плагин клиента: ресурс симуляции, камера, ввод.

use bevy::prelude::*;

use crate::render::{
    SpritesGeneration, WorldSpritesGeneration, sync_agent_sprites, sync_world_sprites,
    update_agent_sprites, update_ship_sprites,
};
use crate::sim_bridge::{SAVE_PATH, SimBridge};
use crate::ui::{setup_ui, update_ui};

/// Шаг изменения скорости по клавишам Up/Down.
const SPEED_STEP: f32 = 0.5;

/// Плагин SEE.
pub struct SeePlugin;

impl Plugin for SeePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SimResource(SimBridge::new(42, 5).with_demo_reputation()))
            .init_resource::<SpritesGeneration>()
            .init_resource::<WorldSpritesGeneration>()
            .add_systems(Startup, (setup_camera, setup_ui))
            .add_systems(
                Update,
                (
                    keyboard_input,
                    sim_update,
                    sync_agent_sprites,
                    sync_world_sprites,
                    update_agent_sprites,
                    update_ship_sprites,
                    update_ui,
                )
                    .chain(),
            );
    }
}

/// Ресурс: `SimBridge` в ECS.
#[derive(Resource)]
pub struct SimResource(pub SimBridge);

/// Создаёт 2D-камеру.
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Обновляет `SimBridge` каждый кадр.
fn sim_update(time: Res<Time>, mut sim: ResMut<SimResource>) {
    sim.0.update(time.delta_secs());
}

/// Клавиши: Space — пауза, Up/Down — скорость, F5 — сохранить, F9 — загрузить,
/// G — сгенерировать сцену, R — пересчитать демо-репутацию, T — цикл ставки налога, Esc — выход.
fn keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut sim: ResMut<SimResource>,
    mut exit: EventWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Space) {
        sim.0.toggle_pause();
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        let speed = sim.0.speed + SPEED_STEP;
        sim.0.set_speed(speed);
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        let speed = sim.0.speed - SPEED_STEP;
        sim.0.set_speed(speed);
    }
    if keys.just_pressed(KeyCode::F5) {
        match sim.0.save(std::path::Path::new(SAVE_PATH)) {
            Ok(()) => info!("Сохранено в {SAVE_PATH}"),
            Err(e) => warn!("Ошибка сохранения: {e}"),
        }
    }
    if keys.just_pressed(KeyCode::F9) {
        match sim.0.load(std::path::Path::new(SAVE_PATH)) {
            Ok(()) => info!("Загружено из {SAVE_PATH}"),
            Err(e) => warn!("Ошибка загрузки: {e}"),
        }
    }
    if keys.just_pressed(KeyCode::KeyG) {
        let context = format!(
            "Тик {}, агентов {}",
            sim.0.world.time.tick,
            sim.0.world.agents.len()
        );
        match sim.0.generate_scene(&context) {
            Ok(()) => info!("Сцена сгенерирована"),
            Err(e) => warn!("Ошибка генерации: {e}"),
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        sim.0.demo_cycle_reputation();
        info!("Демо-репутация пересчитана");
    }
    if keys.just_pressed(KeyCode::KeyT) {
        let rate = sim.0.cycle_tax_rate();
        info!("Ставка налога: {rate}%");
    }
    if keys.just_pressed(KeyCode::Escape) {
        exit.send(AppExit::Success);
    }
}
