// TypeScript type definitions

export interface ModelMetadata {
  path: string;
  sizeMb: number;
  quantization: string;
  parameters: string;
  capabilities: string[];
  recommendedUseCase: string;
  modelName: string;
}

export enum InferenceMode {
  External = 'external',
  Internal = 'internal',
}

export interface AppConfig {
  inferenceMode: InferenceMode;
  modelPath: string;
  apiBaseUrl: string;
  temperature: number;
  maxTokens: number;
}

export interface InferenceStats {
  tokensPerSecond: number;
  vramUsageMb: number;
  avgPromptTokens: number;
  avgCompletionTokens: number;
}
