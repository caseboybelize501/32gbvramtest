import React, { useState } from 'react';

interface ScanProgress {
  scannedDrives: string[];
  totalFilesFound: number;
  totalSizeMb: number;
  completed: boolean;
}

const SystemScanner: React.FC = () => {
  const [progress, setProgress] = useState<ScanProgress>({
    scannedDrives: [],
    totalFilesFound: 0,
    totalSizeMb: 0,
    completed: false,
  });
  
  const [isScanning, setIsScanning] = useState<boolean>(false);
  
  const startScan = () => {
    setIsScanning(true);
    
    // Simulate scanning progress
    setTimeout(() => {
      setProgress({
        scannedDrives: ['C:', 'D:'],
        totalFilesFound: 12,
        totalSizeMb: 4567,
        completed: true,
      });
      setIsScanning(false);
    }, 3000);
  };
  
  return (
    <div className="system-scanner">
      <h3>System Scanner</h3>
      
      <button onClick={startScan} disabled={isScanning} className="scan-button">
        {isScanning ? 'Scanning...' : 'Scan System for Models'}
      </button>
      
      {progress.completed && (
        <div className="scan-results">
          <h4>Scan Results</h4>
          <p>Scanned drives: {progress.scannedDrives.join(', ')}</p>
          <p>Total files found: {progress.totalFilesFound}</p>
          <p>Total size: {progress.totalSizeMb} MB</p>
        </div>
      )}
      
      {!progress.completed && !isScanning && (
        <div className="scan-instructions">
          <p>Click "Scan System for Models" to search your drives for GGUF models.</p>
          <p>The scanner will look in:</p>
          <ul>
            <li>C:\Models\LLM</li>
            <li>D:\Models\LLM</li>
            <li>\Users\[username]\.lmstudio</li>
            <li>\Users\[username]\.ollama</li>
            <li>\Users\[username]\.cache</li>
            <li>\Users\[username]\.huggingface</li>
          </ul>
        </div>
      )}
    </div>
  );
};

export default SystemScanner;
