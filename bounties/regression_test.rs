#[cfg(test)]
mod tests {
    use latent_world_model_benchmark::{generate_trajectory, LinearDynamicsPredictor, Predictor};
    #[test]
    fn test_regression_dynamics_consistency() {
        let traj = generate_trajectory(10, [1.0, 0.0], 0.1, 0.0);
        let model = LinearDynamicsPredictor { alpha: 0.85, beta: 0.35 };
        let s1 = model.step(traj.states[0], traj.actions[0]);
        assert!((s1[0] - traj.states[1][0]).abs() < 1e-9);
    }
}