# Flux AI Framework

---

## 1. Overview

Flux includes a built-in AI/ML framework for tensor computation, neural networks, inference, and integration with existing ML ecosystems (PyTorch, TensorFlow, ONNX).

---

## 2. Tensor API

### 2.1 Creating Tensors

```flux
use flux.ai.{Tensor, Device}

// From data
let t = Tensor.from([1.0, 2.0, 3.0, 4.0])
let matrix = Tensor.from([[1.0, 2.0], [3.0, 4.0]])

// Zeros and ones
let zeros = Tensor.zeros([3, 4])
let ones = Tensor.ones([2, 2])

// Random
let random = Tensor.randn([32, 784])  // Normal distribution
let uniform = Tensor.rand([10, 10])   // Uniform [0, 1)

// On GPU
let gpu_tensor = Tensor.zeros([1024, 1024]).to(Device.CUDA(0))
```

### 2.2 Operations

```flux
let a = Tensor.from([[1.0, 2.0], [3.0, 4.0]])
let b = Tensor.from([[5.0, 6.0], [7.0, 8.0]])

// Arithmetic
let sum = a + b
let product = a * b        // Element-wise
let matmul = a.matmul(b)   // Matrix multiplication

// Reduction
let total = a.sum()
let mean = a.mean()
let max_val = a.max()

// Reshaping
let flat = a.reshape([4])
let expanded = a.unsqueeze(0)  // Add batch dimension

// Slicing
let row = matrix[0]            // First row
let col = matrix[:, 0]        // First column
let sub = matrix[0..2, 1..3]  // Submatrix
```

### 2.3 Automatic Differentiation

```flux
use flux.ai.autograd

let x = Tensor.from([2.0]).requires_grad()
let y = x * x + 3 * x + 1    // y = x² + 3x + 1

y.backward()                   // Compute gradients
print(x.grad)                 // dy/dx = 2x + 3 = 7.0
```

---

## 3. Neural Networks

### 3.1 Defining Models

```flux
use flux.ai.nn.*

struct MLP: Module {
    fc1: Linear
    fc2: Linear
    fc3: Linear

    fn new(input_size: Int, hidden_size: Int, output_size: Int) -> MLP {
        return MLP {
            fc1: Linear.new(input_size, hidden_size)
            fc2: Linear.new(hidden_size, hidden_size)
            fc3: Linear.new(hidden_size, output_size)
        }
    }

    fn forward(self, x: Tensor) -> Tensor {
        let h1 = self.fc1.forward(x).relu()
        let h2 = self.fc2.forward(h1).relu()
        return self.fc3.forward(h2)
    }
}
```

### 3.2 Common Layers

| Layer | Description |
|-------|-------------|
| `Linear(in, out)` | Fully connected layer |
| `Conv2d(in_ch, out_ch, kernel)` | 2D convolution |
| `BatchNorm(features)` | Batch normalization |
| `Dropout(rate)` | Dropout regularization |
| `LSTM(input, hidden)` | LSTM recurrent layer |
| `TransformerEncoder(d_model, nhead)` | Transformer encoder |
| `Embedding(vocab, dim)` | Embedding layer |
| `LayerNorm(features)` | Layer normalization |

### 3.3 Training Loop

```flux
use flux.ai.{nn, optim, data}

fn train(model: &mut MLP, dataset: Dataset, epochs: Int) {
    let optimizer = optim.Adam.new(model.parameters(), lr: 0.001)
    let loss_fn = nn.CrossEntropyLoss.new()

    for epoch in 0..epochs {
        mut total_loss = 0.0
        mut batches = 0

        for (inputs, targets) in dataset.batches(batch_size: 32) {
            // Forward pass
            let predictions = model.forward(inputs)
            let loss = loss_fn.compute(predictions, targets)

            // Backward pass
            optimizer.zero_grad()
            loss.backward()
            optimizer.step()

            total_loss += loss.item()
            batches += 1
        }

        let avg_loss = total_loss / batches as Float64
        print("Epoch {epoch + 1}/{epochs} — Loss: {avg_loss:.4}")
    }
}
```

---

## 4. Model Loading

### 4.1 ONNX Runtime

```flux
use flux.ai.onnx

let model = onnx.load("model.onnx")

let input = Tensor.randn([1, 3, 224, 224])
let output = model.run({"input": input})

let predictions = output["output"]
let class_id = predictions.argmax()
print("Predicted class: {class_id}")
```

### 4.2 PyTorch Models

```flux
use flux.ai.torch_interop

let model = torch_interop.load("model.pt")
let output = model.forward(input_tensor)
```

### 4.3 TensorFlow Models

```flux
use flux.ai.tf_interop

let model = tf_interop.load_saved_model("saved_model/")
let output = model.predict(input_tensor)
```

---

## 5. GPU Acceleration

```flux
use flux.ai.{Device, Tensor}

// Check GPU availability
if Device.cuda_available() {
    print("CUDA GPUs: {Device.cuda_count()}")
}

if Device.metal_available() {
    print("Metal GPU available")
}

// Move model to GPU
let device = Device.CUDA(0)
let model = MLP.new(784, 256, 10).to(device)

// Data on GPU
let input = Tensor.randn([32, 784]).to(device)
let output = model.forward(input)
```

### 5.1 Supported Backends

| Backend | Platforms | Use Case |
|---------|-----------|----------|
| CUDA | NVIDIA GPUs | Training and inference |
| Metal | Apple GPUs | macOS/iOS inference |
| Vulkan Compute | Cross-platform | General GPU compute |
| CPU (BLAS) | All | Fallback, small models |

---

## 6. LLM Inference

```flux
use flux.ai.llm

// Load a language model
let model = llm.load("models/llama-7b.gguf", config: LlmConfig {
    context_length: 4096
    gpu_layers: 32
    threads: 8
})

// Generate text
let response = model.generate("What is Flux?", config: GenerateConfig {
    max_tokens: 256
    temperature: 0.7
    top_p: 0.9
})

print(response.text)

// Streaming generation
for token in model.stream("Explain quantum computing") {
    print(token, end: "")
}

// Chat interface
let chat = model.chat()
chat.system("You are a helpful assistant.")
let reply = chat.user("What is the capital of France?")
print(reply)
```

---

## 7. Embeddings

```flux
use flux.ai.embeddings

let model = embeddings.load("all-MiniLM-L6-v2")

// Generate embeddings
let embedding = model.encode("Hello, World!")
print("Dimension: {embedding.shape}")  // [384]

// Batch encoding
let texts = ["Hello", "World", "Flux is awesome"]
let embeddings = model.encode_batch(texts)

// Similarity
let similarity = embeddings.cosine_similarity(embeddings[0], embeddings[2])
print("Similarity: {similarity}")
```

---

## 8. Computer Vision

```flux
use flux.ai.vision

// Image classification
let classifier = vision.ImageClassifier.load("resnet50")
let image = vision.load_image("photo.jpg")
let predictions = classifier.predict(image, top_k: 5)

for (label, confidence) in predictions {
    print("{label}: {confidence:.2%}")
}

// Object detection
let detector = vision.ObjectDetector.load("yolov8")
let detections = detector.detect(image, threshold: 0.5)

for det in detections {
    print("{det.label} ({det.confidence:.2%}) at [{det.x}, {det.y}, {det.w}, {det.h}]")
}
```

---

## 9. Speech

```flux
use flux.ai.speech

// Speech recognition
let recognizer = speech.Recognizer.load("whisper-base")
let transcript = recognizer.transcribe("audio.wav")
print("Transcript: {transcript.text}")

// Text to speech
let synthesizer = speech.Synthesizer.load("tts-model")
let audio = synthesizer.speak("Hello from Flux!")
audio.save("output.wav")
```

---

## 10. Data Processing

```flux
use flux.ai.data

// Dataset
let dataset = data.ImageFolder("data/train/", transform: data.Compose([
    data.Resize(256, 256),
    data.CenterCrop(224, 224),
    data.Normalize(mean: [0.485, 0.456, 0.406], std: [0.229, 0.224, 0.225]),
    data.ToTensor(),
]))

// DataLoader
let loader = data.DataLoader.new(dataset, batch_size: 32, shuffle: true, num_workers: 4)

for (images, labels) in loader {
    let output = model.forward(images)
    // ...
}

// CSV Dataset
let tabular = data.CsvDataset.load("data.csv", target_column: "price")
let (train, test) = tabular.split(ratio: 0.8)
```

---

## 11. Model Saving and Deployment

```flux
// Save model
model.save("model.flux-model")

// Load model
let loaded = MLP.load("model.flux-model")

// Export to ONNX
model.export_onnx("model.onnx", sample_input: Tensor.randn([1, 784]))

// Serve model as API
use flux.ai.serving

let server = serving.ModelServer.new(model, port: 8080)
server.start()
// POST /predict with JSON body → returns predictions
```
