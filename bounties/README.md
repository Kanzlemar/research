# Research Literature Review: World Models & Continual Learning

## Literature Matrix
| Topic | Key Reference | Identifier | License | Code Available |
| :--- | :--- | :--- | :--- | :--- |
| Active Inference | Friston et al. (2017) | arXiv:1705.06444 | CC-BY | Yes (ActiveInference.org) |
| JEPA | LeCun (2022) | ICLR 2023 | MIT | Yes (FAIR) |
| Continual Learning | Parisi et al. (2019) | arXiv:1802.07569 | CC-BY | Yes (Avalanche) |

## Baseline Recommendations
- **World Models**: Use `latent-world-model-benchmark` for MSE-based rollout evaluation.
- **Planning**: Use `active-inference-benchmark` for EFE-based epistemic planning.

## Benchmark Protocol
1. **Rollout**: 1/5/20-step MSE on synthetic trajectories.
2. **Planning**: Compare `plan_exact` vs `plan_bounded_beam` vs `plan_greedy` using EFE decomposition.
3. **Robustness**: Verify OOD shift performance and missing-observation handling.
