use active_inference_benchmark::{bayesian_update, CategoricalPomdp};

#[test]
fn test_persistent_belief_graph_updates() {
    // Setup: 2 states, 2 observations
    let pomdp = CategoricalPomdp {
        num_states: 2,
        num_obs: 2,
        num_actions: 1,
        a_matrix: vec![vec![0.8, 0.2], vec![0.2, 0.8]],
        b_tensor: vec![vec![vec![1.0, 0.0], vec![0.0, 1.0]]],
        c_prefs: vec![0.5, 0.5],
    };

    let mut belief = vec![0.5, 0.5];
    let observations = vec![0, 0, 1]; // Sequence of observations

    // Incremental update simulation
    for obs in observations {
        belief = bayesian_update(&belief, &pomdp.a_matrix, obs);
    }

    // Verify convergence towards state 0 after two O0 observations
    assert!(belief[0] > belief[1]);
    // Verify shift after O1
    let final_belief = bayesian_update(&belief, &pomdp.a_matrix, 1);
    assert!(final_belief[1] > final_belief[0]);
}
