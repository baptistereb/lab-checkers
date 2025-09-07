## 1. Exploration depth
### Initial tests to start determining which exploration depth should be used.

Tests performed on the `SRV-GEI-GPU1` server against `MINIMAX(depth:6)` with 200 games per exploration_depth.

Score(\%) = 100 \* (wins+0.5\*draws) / games_numbers

<!--
| exploration_depth | Timeout(ms) | Score (%) | Games | Wins |
|-------------------|-------------|-----------|-------|------|
| 1.                | 1           | 24.5      | 200   | -    |
| 0.2               | 500         | 90.25     | 200   | 167  |
| 0.21              | 500         | 87.5      | 200   | 163  |
| 0.22              | 500         | 87.25     | 200   | 162  |
| 0.23              | 500         | 93.75     | 200   | 181  |
| 0.24              | 500         | 91.25     | 200   | 174  |
| 0.25              | 500         | 92.5      | 200   | 178  |
| 0.26              | 500         | 92.25     | 200   | 175  |
| 0.27              | 500         | 92        | 200   | 173  |
| 0.28              | 500         | 93        | 200   | 176  |
| 0.29              | 500         | 94.25     | 200   | 181  |
| 0.3               | 500         | 92.5      | 200   | 176  |
| 0.31              | 500         | 93.75     | 200   | 180  |
| 0.32              | 500         | 92        | 200   | 175  |
| 0.33              | 500         | 91.5      | 200   | 173  |
| 0.34              | 500         | 94.5      | 200   | 179  |
| 0.35              | 500         | 95        | 200   | 182  |
| 0.36              | 500         | 93        | 200   | 175  |
| 0.37              | 500         | 94.25     | 200   | 180  |
| 0.38              | 500         | 91.75     | 200   | 169  |
| 0.39              | 500         | 92.75     | 200   | 175  |
| 0.4               | 500         | 92.25     | 200   | 175  |
| 0.41              | 500         | 93.75     | 200   | 181  |
| 0.42              | 500         | 92.5      | 200   | 174  |
| 0.43              | 500         | 92        | 200   | 173  |
| 0.44              | 500         | 91.25     | 200   | 166  |
| 0.45              | 500         | 92.5      | 200   | 173  |
| 0.46              | 500         | 89.25     | 200   | 162  |
| 0.47              | 500         | 89.25     | 200   | 162  |
| 0.48              | 500         | 90.75     | 200   | 168  |
| 0.49              | 500         | 87.5      | 200   | 155  |
| 0.5               | 500         | 88        | 200   | 156  |
| 0.51              | 500         | 91.25     | 200   | 166  |
| 0.52              | 500         | 88.25     | 200   | 161  |
| 0.53              | 500         | 87.5      | 200   | 155  |
| 0.54              | 500         | 86        | 200   | 152  |
| 0.55              | 500         | 88        | 200   | 158  |
| 0.56              | 500         | 88        | 200   | 159  |
| 0.57              | 500         | 87.25     | 200   | 156  |
| 0.58              | 500         | 88.5      | 200   | 160  |
| 0.59              | 500         | 90.75     | 200   | 167  |
| 0.6               | 500         | 87        | 200   | 155  |
| 0.61              | 500         | 84.5      | 200   | 147  |
| 0.62              | 500         | 84.75     | 200   | 145  |
| 0.63              | 500         | 83.5      | 200   | 142  |
| 0.64              | 500         | 82.75     | 200   | 140  |
| 0.65              | 500         | 81.25     | 200   | 135  |
| 0.66              | 500         | 83.75     | 200   | 142  |
| 0.67              | 500         | 81.25     | 200   | 139  |
| 0.68              | 500         | 81.25     | 200   | 137  |
| 0.69              | 500         | 82.75     | 200   | 143  |
| 0.7               | 500         | 77.75     | 200   | 130  |
| 0.71              | 500         | 78.5      | 200   | 127  |
| 0.72              | 500         | 79.5      | 200   | 131  |
| 0.73              | 500         | 83        | 200   | 140  |
| 0.74              | 500         | 76.75     | 200   | 124  |
| 0.75              | 500         | 75.5      | 200   | 119  |
| 0.76              | 500         | 80.5      | 200   | 140  |
| 0.77              | 500         | 77.75     | 200   | 123  |
| 0.78              | 500         | 75        | 200   | 118  |
| 0.79              | 500         | 77.25     | 200   | 127  |
-->

![img.png](.github/others/img.png)

> What we observe is that not only is the score better around 0.35, but also the gap between the score and the number of wins decreases (which means there are also fewer draws). Therefore, we will choose 0.35 as the exploration depth.

### Benchmark with 0.35 as exploration_depth
To have an initial point of comparison, I ran a benchmark on 100k games on April 8th, always against `Minimax at depth 6` on `SRV-GEI-GPU1`, to see whether future versions of the code will be more optimized or not.

| exploration_depth | Timeout(ms) | Score (%) | Games  | Wins  | Looses | Draws  | Runtime    |
|-------------------|-------------|-----------|--------|-------|--------|--------|------------|
| 0.35              | 500         | 92.4575   | 100000 | 87064 | 2149   | 10787  | 7h 47m 34s |


Also trying `MCTS white vs MCTS black` with `0.35` as exploration_depth on `SRV-GEI-GPU1` :

| exploration_depth | Timeout(ms) | Score (%) | Games | Wins   | Looses | Draws | Runtime |
|-------------------|-------------|-----------|-------|--------|--------|-------|---------|
| 0.35              | 500         | 47.19     | 10000 | 1649   | 2211   | 6140  | 1h 56m  |


## 2. Optimisations

### First try : few optimizations and cleaning
After a few optimizations (like loops, variables, and cleaning up the code a bit), with a `500ms` timeout and an exploration depth of `0.35` against `Minimax(detph:6)` on `SRV-GEI-GPU1`.
|Score (%) | Games | Wins   | Looses | Draws | Runtime |
|----------|-------|--------|--------|-------|---------|
|92.685    | 10000 | 8732   | 195    | 1073  | 47m     |

> It doesn't change much, but it seems slightly better.

### Second try : another heuristic against minimax
```rust
pub fn select_pucb(&mut self, board: &Board) -> Option<Action> {
        let node = self.nodes.get_mut(board)?;

        // Calculer directement la variance de beta sans méthode externe
        let evaluations: Vec<f32> = node.out_edges.iter().map(|e| e.eval).collect();
        let mean = evaluations.iter().copied().sum::<f32>() / evaluations.len() as f32;

        let variance = evaluations.iter().map(|&eval| (eval - mean).powi(2)).sum::<f32>() / evaluations.len() as f32;

        let stddev = variance.sqrt();
        self.beta = stddev;

        let ln_count = (node.count as f32).ln();
        let is_my_turn = board.turn == self.color;

        let mut best_action = None;
        let mut best_score = f32::NEG_INFINITY;

        // Calculer les scores
        for edge in &node.out_edges {
            let score = if edge.visits == 0 {
                f32::INFINITY
            } else {
                let exploitation = if is_my_turn {
                    edge.eval
                } else {
                    -edge.eval
                };
                let exploration = self.exploration_weight * (2.0 * ln_count / edge.visits as f32).sqrt();
                exploitation + exploration * (1. / (1. + self.beta)).sqrt()
            };

            if score > best_score {
                best_score = score;
                best_action = Some(edge.action.clone()); // clone ok si Action est petit
            }
        }

        best_action
    }
```

On `SRV-GEI-GPU1` :
| beta | Score(%)  | Wins | Looses | Draws | Games |
|------|-----------|------|--------|-------|-------|
| 0.5  | 85.1      | 790  | 88     | 122   | 1000  |
| 1.   | 85.6      | 804  | 92     | 104   | 1000  |
| 1.5  | 85.15     | 793  | 90     | 117   | 1000  |
| 2.   | 84.1      | 791  | 109    | 100   | 1000  |
| 2.5  | 86.6      | 807  | 75     | 118   | 1000  |
| 3.   | 86.3      | 807  | 81     | 112   | 1000  |
| 3.5  | 86.3      | 808  | 82     | 110   | 1000  |
| 4.   | 85.9      | 808  | 90     | 102   | 1000  |
| 4.5  | 85.5      | 788  | 78     | 134   | 1000  |

> It's pretty bad => we will not keep this modification.

### Third try : Evaluate the highest number of captures first
We modify the select_ucb1 in order to select the move that will result in the most moves (and thus captures). This way, it will first evaluate the moves that are most interesting, and then there will be a timeout on the other moves to evaluate.

In the `select_ucb1` function :
```rust
// we will sort the out_edges by their number of captures to maximize captures
let mut sorted_edges: Vec<_> = node.out_edges.iter().collect(); // .collect allows transforming into a collection
sorted_edges.sort_by(|a, b| b.action.num_moves().cmp(&a.action.num_moves())); // here we sort in descending order

for edge in sorted_edges {
...
}
```
**Results** :
**Performed on `SRV-GEI-GPU2`, Incomparable to the previous tests performed with `SRV-GEI-GPU1` !**

| Score (%) | Timeout | Games | Wins  | Looses | Draws | Machine used          | Runtime |
|-----------|---------|-------|-------|--------|-------|-----------------------|---------|
| 86.62     | 500ms   | 30000 | 24331 | 2360   | 3309  | **Without** sorting   | 2h10    |
| 86.39     | 500ms   | 30000 | 24178 | 2344   | 3478  | **With** sorting      | 2h20    |
| 81.67     | 100ms   | 30    | 21    | 2      | 7     | **Without** sorting   | 45s     |
| 53.33     | 100ms   | 30    | 12    | 10     | 8     | **With** sorting      | 26s     |


Because *it work on my machine*, i tried a benchmark on `SRV-GEI-GPU2`, and it's slightly better on a larger number of games.
> It seems useless, and the sorting adds extra computation, so we’re not keeping it.
>
>- For a large timeout, the benefit is nonexistent and appears negligible.
>- For a small timeout, it adds overhead without providing any advantage during execution, so it's better to leave it out.

