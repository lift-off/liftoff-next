//! The residual network of NeuralFoil, size "xlarge", without its boundary layer outputs.

use std::sync::LazyLock;

pub const INPUT_COUNT: usize = 26;
const OUTPUT_COUNT: usize = 6;
const WIDTH: usize = 392;
const BLOCK_COUNT: usize = 4;

/// Fits the activations of one batch into the processor cache.
const BATCH_SIZE: usize = 32;
const LANE_COUNT: usize = 8;

/// Shape weights of the upper side (8) and lower side (8), leading edge weight, trailing edge
/// thickness, angle of attack (3), Reynolds number, Mach number, Ncrit, forced transition on the
/// upper and lower side. All scaled.
pub type LatentInput = [f64; INPUT_COUNT];

/// Confidence, lift, drag, moment, transition on the upper and lower side. All scaled.
pub type LatentOutput = [f64; OUTPUT_COUNT];

/// Written by `tools/airfoils/export_neuralfoil_weights.py`, which also describes the format.
static WEIGHTS: &[u8] = include_bytes!("../weights/neuralfoil-0.4.3-xlarge.bin");

static NETWORK: LazyLock<Network> = LazyLock::new(Network::load);

struct Network {
    training_data: TrainingData,
    input: Layer,
    blocks: Vec<[Layer; 2]>,
    output: Layer,
}

/// Where the training data lies in the input space.
struct TrainingData {
    mean: Vec<f64>,
    whitener: Vec<LatentInput>,
    offset: f64,
}

struct Layer {
    input_count: usize,
    weights: Vec<f32>,
    biases: Vec<f32>,
}

pub fn evaluate(inputs: &[LatentInput]) -> Vec<LatentOutput> {
    inputs
        .chunks(BATCH_SIZE)
        .flat_map(|batch| NETWORK.evaluate_batch(batch))
        .collect()
}

impl Network {
    fn load() -> Self {
        let mut reader = Reader(WEIGHTS);
        let network = Self {
            training_data: TrainingData {
                mean: reader.read_f64(INPUT_COUNT),
                whitener: reader
                    .read_f64(INPUT_COUNT * INPUT_COUNT)
                    .as_chunks()
                    .0
                    .to_vec(),
                offset: reader.read_f64(1)[0],
            },
            input: reader.read_layer(INPUT_COUNT, WIDTH),
            blocks: (0..BLOCK_COUNT)
                .map(|_| [(); 2].map(|()| reader.read_layer(WIDTH, WIDTH)))
                .collect(),
            output: reader.read_layer(WIDTH, OUTPUT_COUNT),
        };
        assert!(reader.0.is_empty(), "the weights have an unexpected size");
        network
    }

    /// Averages each case with its mirror image, so that symmetric airfoils give exactly symmetric
    /// results.
    fn evaluate_batch(&self, inputs: &[LatentInput]) -> Vec<LatentOutput> {
        let both: Vec<f32> = inputs
            .iter()
            .copied()
            .chain(inputs.iter().map(mirror_input))
            .flatten()
            .map(|value| value as f32)
            .collect();
        let outputs = self.output.apply(&self.hidden_activations(&both));
        let (direct, mirrored) = outputs.split_at(inputs.len() * OUTPUT_COUNT);
        let (direct, _) = direct.as_chunks::<OUTPUT_COUNT>();
        let (mirrored, _) = mirrored.as_chunks::<OUTPUT_COUNT>();
        direct
            .iter()
            .zip(mirrored)
            .zip(inputs)
            .map(|((direct, mirrored), input)| {
                let mirrored = mirror_output(mirrored);
                let mut output: LatentOutput =
                    std::array::from_fn(|i| (f64::from(direct[i]) + mirrored[i]) / 2.0);
                output[0] -= self.training_data.distance(input) / (2 * INPUT_COUNT) as f64;
                output
            })
            .collect()
    }

    fn hidden_activations(&self, inputs: &[f32]) -> Vec<f32> {
        let mut trunk = self.input.apply(inputs);
        squareplus(&mut trunk);
        for (index, [first, second]) in self.blocks.iter().enumerate() {
            let mut branch = trunk.clone();
            if index > 0 {
                squareplus(&mut branch);
            }
            let mut branch = first.apply(&branch);
            squareplus(&mut branch);
            for (sum, value) in trunk.iter_mut().zip(second.apply(&branch)) {
                *sum += value;
            }
        }
        trunk
    }
}

impl TrainingData {
    /// Squared Mahalanobis distance, averaged over the input and its mirror image.
    fn distance(&self, input: &LatentInput) -> f64 {
        let squares = self.whitener.iter().map(|row| {
            row.iter()
                .zip(input.iter().zip(&self.mean))
                .map(|(weight, (value, mean))| weight * (value - mean))
                .sum::<f64>()
                .powi(2)
        });
        squares.sum::<f64>() + self.offset
    }
}

impl Layer {
    /// Inputs and outputs hold one case after the other.
    fn apply(&self, inputs: &[f32]) -> Vec<f32> {
        let output_count = self.biases.len();
        let mut outputs = vec![0.0; inputs.len() / self.input_count * output_count];
        let rows = self.weights.chunks_exact(self.input_count);
        for (row_index, (row, bias)) in rows.zip(&self.biases).enumerate() {
            let cases = inputs.chunks_exact(self.input_count);
            for (case, output) in cases.zip(outputs.chunks_exact_mut(output_count)) {
                output[row_index] = dot(row, case) + bias;
            }
        }
        outputs
    }
}

/// Sums in lanes because the compiler may not reorder a plain sum to use vector instructions.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let (a_lanes, a_rest) = a.as_chunks::<LANE_COUNT>();
    let (b_lanes, b_rest) = b.as_chunks::<LANE_COUNT>();
    let mut sums = [0.0; LANE_COUNT];
    for (a, b) in a_lanes.iter().zip(b_lanes) {
        for lane in 0..LANE_COUNT {
            sums[lane] += a[lane] * b[lane];
        }
    }
    let rest: f32 = a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum();
    sums.iter().sum::<f32>() + rest
}

fn squareplus(values: &mut [f32]) {
    for value in values {
        *value = 0.5 * (*value + (1.0 + *value * *value).sqrt());
    }
}

/// Turns the airfoil and the flow upside down.
fn mirror_input(input: &LatentInput) -> LatentInput {
    let mut mirrored = *input;
    for i in 0..8 {
        mirrored[i] = -input[8 + i];
        mirrored[8 + i] = -input[i];
    }
    mirrored[16] = -input[16];
    mirrored[18] = -input[18];
    mirrored.swap(24, 25);
    mirrored
}

fn mirror_output(output: &[f32; OUTPUT_COUNT]) -> LatentOutput {
    [
        output[0], -output[1], output[2], -output[3], output[5], output[4],
    ]
    .map(f64::from)
}

struct Reader(&'static [u8]);

impl Reader {
    fn read_layer(&mut self, input_count: usize, output_count: usize) -> Layer {
        Layer {
            input_count,
            weights: self.read_f32(input_count * output_count),
            biases: self.read_f32(output_count),
        }
    }

    fn read_f32(&mut self, count: usize) -> Vec<f32> {
        self.read(count, f32::from_le_bytes)
    }

    fn read_f64(&mut self, count: usize) -> Vec<f64> {
        self.read(count, f64::from_le_bytes)
    }

    fn read<const SIZE: usize, T>(&mut self, count: usize, decode: fn([u8; SIZE]) -> T) -> Vec<T> {
        let (bytes, rest) = self.0.split_at(count * SIZE);
        self.0 = rest;
        let (numbers, _) = bytes.as_chunks::<SIZE>();
        numbers.iter().copied().map(decode).collect()
    }
}
