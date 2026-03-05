import React, { useState, useEffect } from 'react';

interface InferenceStats {
  tokensPerSecond: number;
  vramUsageMb: number;
  avgPromptTokens: number;
  avgCompletionTokens: number;
}

const InferenceStats: React.FC = () => {
  const [stats, setStats] = useState<InferenceStats>({
    tokensPerSecond: 0,
    vramUsageMb: 0,
    avgPromptTokens: 0,
    avgCompletionTokens: 0,
  });
  
  const [isRunning, setIsRunning] = useState<boolean>(false);
  
  // Simulate stats updates
  useEffect(() => {
    if (isRunning) {
      const interval = setInterval(() => {
        setStats(prev => ({
          tokensPerSecond: Math.floor(Math.random() * 200) + 50,
          vramUsageMb: Math.floor(Math.random() * 4096) + 1024,
          avgPromptTokens: Math.floor(Math.random() * 100) + 20,
          avgCompletionTokens: Math.floor(Math.random() * 200) + 50,
        }));
      }, 1000);
      
      return () => clearInterval(interval);
    }
  }, [isRunning]);
  
  const toggleStats = () => {
    setIsRunning(!isRunning);
  };
  
  return (
    <div className="inference-stats">
      <button onClick={toggleStats} className="stats-toggle">
        {isRunning ? 'Stop Stats' : 'Start Stats'}
      </button>
      
      <div className="stats-grid">
        <div className="stat-card">
          <h4>Tokens/sec</h4>
          <p className="value">{stats.tokensPerSecond.toFixed(1)}</p>
        </div>
        
        <div className="stat-card">
          <h4>VRAM Usage</h4>
          <p className="value">{stats.vramUsageMb} MB</p>
        </div>
        
        <div className="stat-card">
          <h4>Prompt Tokens</h4>
          <p className="value">{stats.avgPromptTokens}</p>
        </div>
        
        <div className="stat-card">
          <h4>Completion Tokens</h4>
          <p className="value">{stats.avgCompletionTokens}</p>
        </div>
      </div>
    </div>
  );
};

export default InferenceStats;
