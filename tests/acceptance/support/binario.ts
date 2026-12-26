import { existsSync } from 'node:fs';
import { resolve } from 'node:path';

export const raiz = resolve(__dirname, '../../..');

export const binario = resolve(
  raiz,
  process.env.CARGO_TARGET_DIR || 'target',
  'debug',
  process.platform === 'win32' ? 'servidor.exe' : 'servidor',
);

export function exigirBinario() {
  if (!existsSync(binario)) throw new Error('Compila primero: cargo build --workspace');
  return binario;
}
