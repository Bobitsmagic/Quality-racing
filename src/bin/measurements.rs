use quality_framework::quality_racing::{
    car::CarState,
    car_physics::{
        axis_turning::{self, AxisTurning},
        physic_variation::PhysicVariation,
    },
    control_state::ControlState,
};

fn main() {
    const UPDATES_PER_SECOND: f64 = 100.0;

    let mut phys = AxisTurning::new();

    const BIN_COUNT: usize = 100;
    let mut radius_per_speed = [0.0; BIN_COUNT];
    let mut count_per_speed = [0; BIN_COUNT];

    let mut car = CarState::default();

    car = phys.update(
        car,
        1.0 / UPDATES_PER_SECOND,
        &ControlState {
            gas: 1.0,
            brake: 0.0,
            steering: 0.0,
        },
    );

    while phys.speed < axis_turning::MAX_SPEED * 0.99 {
        for _ in 0..100 {
            car = phys.update(
                car,
                1.0 / UPDATES_PER_SECOND,
                &ControlState {
                    gas: 0.0,
                    brake: 0.0,
                    steering: 1.0,
                },
            );

            let speed = car.velocity.length();
            let radius = car.estimate_current_turn_radius();

            let bin = (speed / axis_turning::MAX_SPEED * BIN_COUNT as f64) as usize;

            radius_per_speed[bin] += radius;
            count_per_speed[bin] += 1;
        }

        car = phys.update(
            car,
            1.0 / UPDATES_PER_SECOND,
            &ControlState {
                gas: 0.01,
                brake: 0.0,
                steering: 1.0,
            },
        );
    }

    for i in 0..BIN_COUNT {
        println!("{}", radius_per_speed[i] / count_per_speed[i] as f64);
    }
}
