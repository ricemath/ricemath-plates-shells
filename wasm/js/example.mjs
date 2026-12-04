/** Run from the repository root with the built .wasm path as the argument. */
import {readFile} from 'node:fs/promises';
import {load, PlatesShellsError} from './plates-shells.js';

const m = await load(await readFile(process.argv[2]));
const circular = m.f64.circularUniform(210e9, 0.01, 0.3, 1, 0.5, 1e4, 0);
console.log(`circular: w=${circular.w} mr=${circular.mr}`);
const navier = m.f64.navierUniform(210e9, 0.01, 0.3, 1, 1, 1e4, 0.5, 0.5, 25);
console.log(`navier: w=${navier.w} mx=${navier.mx}`);
const dome = m.f64.sphericalDomeWeight(1000, 10, 0.5);
console.log(`dome: meridian=${dome.n_meridian} hoop=${dome.n_hoop}`);
const sphere = m.f32.spherePressure(1e5, 2);
console.log(`sphere_f32: meridian=${sphere.n_meridian} hoop=${sphere.n_hoop}`);
const cylinder = m.f64.cylinderEdge(210e9, 0.01, 0.3, 2, 100, 1000, 0);
console.log(`cylinder_edge: w=${cylinder.w} mx=${cylinder.mx}`);
try {
  m.f64.spherePressure(2, -3);
  throw new Error('Expected invalid radius to fail');
} catch (error) {
  if (!(error instanceof PlatesShellsError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
