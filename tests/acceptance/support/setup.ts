import { execFileSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { binario, raiz } from './binario';

export default function setup() {
  // Sin binario, cada prueba informa por su cuenta que falta compilar.
  if (!existsSync(binario)) return;
  execFileSync('bash', [resolve(raiz, 'ci/postgres.sh')], { stdio: 'inherit' });
}
