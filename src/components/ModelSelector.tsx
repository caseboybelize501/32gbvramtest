import React, { useState, useEffect } from 'react';

interface Model {
  id: string;
  name: string;
  size: string;
  capabilities: string[];
}

const ModelSelector: React.FC = () => {
  const [models, setModels] = useState<Model[]>([]);
  const [selectedModel, setSelectedModel] = useState<string>('');
  const [inferenceMode, setInferenceMode] = useState<'external' | 'internal'>('internal');
  
  // Mock data - in a real app this would come from the backend
  useEffect(() => {
    const mockModels: Model[] = [
      { id: 'gemma-3-4b-it-heretic', name: 'Gemma-3-4B-it-heretic', size: '2.1 GB', capabilities: ['code', 'chat'] },
      { id: 'qwen3-30b-abliterated', name: 'Qwen3-30B-Abliterated', size: '15.2 GB', capabilities: ['code', 'chat'] },
      { id: 'codestral-22b-heretic', name: 'Codestral-22B-Heretic', size: '11.8 GB', capabilities: ['code', 'chat'] },
      { id: 'qwen2.5-coder-32b', name: 'Qwen2.5-Coder-32B', size: '16.4 GB', capabilities: ['code'] },
    ];
    
    setModels(mockModels);
    setSelectedModel('gemma-3-4b-it-heretic');
  }, []);
  
  const handleModeToggle = () => {
    setInferenceMode(inferenceMode === 'external' ? 'internal' : 'external');
  };
  
  const handleModelChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    setSelectedModel(e.target.value);
  };
  
  return (
    <div className="model-selector">
      <div className="mode-toggle">
        <button 
          onClick={handleModeToggle}
          className={`toggle-button ${inferenceMode === 'external' ? 'external' : 'internal'}`}
        >
          {inferenceMode === 'external' ? 'External LM Studio' : 'Built-in Inference'}
        </button>
      </div>
      
      <div className="model-dropdown">
        <label htmlFor="model-select">Select Model:</label>
        <select 
          id="model-select"
          value={selectedModel}
          onChange={handleModelChange}
          className="model-select"
        >
          {models.map(model => (
            <option key={model.id} value={model.id}>
              {model.name} ({model.size})
            </option>
          ))}
        </select>
      </div>
      
      <div className="model-info">
        <h4>Selected Model Info:</h4>
        {models.filter(m => m.id === selectedModel).map(model => (
          <div key={model.id}>
            <p><strong>Name:</strong> {model.name}</p>
            <p><strong>Size:</strong> {model.size}</p>
            <p><strong>Capabilities:</strong> {model.capabilities.join(', ')}</p>
          </div>
        ))}
      </div>
    </div>
  );
};

export default ModelSelector;
