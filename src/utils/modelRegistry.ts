// Model registry utility functions

import { ModelMetadata } from '../types';

export interface ModelRegistry {
  models: ModelMetadata[];
  lastUpdated: string;
}

export const loadModelRegistry = async (): Promise<ModelRegistry> => {
  try {
    // In a real implementation, this would fetch from the backend
    // For now, returning mock data
    return {
      models: [
        {
          path: 'C:\\Models\\LLM\\gemma-3-4b-it-heretic.gguf',
          sizeMb: 2100,
          quantization: 'Q4_K_M',
          parameters: '4B',
          capabilities: ['code', 'chat'],
          recommendedUseCase: 'coding assistance',
          modelName: 'Gemma-3-4B-it-heretic',
        },
        {
          path: 'D:\\Models\\LLM\\qwen3-30b-abliterated.gguf',
          sizeMb: 15200,
          quantization: 'Q4_K_M',
          parameters: '30B',
          capabilities: ['code', 'chat'],
          recommendedUseCase: 'general-purpose',
          modelName: 'Qwen3-30B-Abliterated',
        },
      ],
      lastUpdated: new Date().toISOString(),
    };
  } catch (error) {
    console.error('Failed to load model registry:', error);
    return { models: [], lastUpdated: '' };
  }
};

export const updateModelRegistry = async (registry: ModelRegistry): Promise<void> => {
  try {
    // In a real implementation, this would save to the backend
    console.log('Updating model registry:', registry);
  } catch (error) {
    console.error('Failed to update model registry:', error);
  }
};
