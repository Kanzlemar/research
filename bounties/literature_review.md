# Literature Review: World Models and Continual Learning

## Matrix
| Topic | Key Reference | License | Code Available |
| :--- | :--- | :--- | :--- |
| Active Inference | Friston et al. (2017) | CC-BY | Yes (bounties/active-inference-benchmark) |
| JEPA | LeCun (2022) | Apache-2.0 | Yes (bounties/latent-world-model-benchmark) |
| Continual Learning | Kirkpatrick et al. (2017) | MIT | Yes (bounties/latent-model-primitives) |

## Baseline Recommendations
- **World Models**: Use `LinearDynamicsPredictor` as the baseline for latent transitions.
- **Planning**: Use `plan_greedy` for low-latency, `plan_exact` for ground-truth EFE verification.

## Benchmark Protocol
1. **Horizon Test**: Evaluate MSE at h=1, 5, 20 steps.
2. **OOD Robustness**: Measure MSE on trajectories with shifted dynamics.
3. **Parity**: Verify Bayesian update and EFE decomposition identities.

## Reproducible References
- Active Inference: `bounties/active-inference-benchmark`
- Latent Models: `bounties/latent-world-model-benchmark`
- Primitives: `bounties/latent-model-primitives`