export interface OpenFileHolder {
  pid: number;
  command: string;
  executablePath: string | null;
  applicationPath: string | null;
  openFileCount: number;
  samplePaths: string[];
}

export interface OpenFileHoldersResult {
  schemaVersion: number;
  /** The path that was searched. */
  path: string;
  holders: OpenFileHolder[];
  elapsedMs: number;
}
