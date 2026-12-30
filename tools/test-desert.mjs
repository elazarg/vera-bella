#!/usr/bin/env node
import assert from 'node:assert/strict';
import { channelProfile, desertRelief } from '../render/js/desert.js';

const nx = 95, ny = 83, cell = 5;
const cx = nx >> 1, cy = ny >> 1, mid = cx + cy * nx;
const grid = f => Float32Array.from({ length: nx * ny }, (_, k) =>
  f(k % nx - cx, Math.floor(k / nx) - cy));

// A level plain stays level across the entire texture, including the corners.
const flat = grid(() => 2.75);
const dry = desertRelief({ nx, ny, cell, height: flat });
assert.deepEqual(dry.surface, flat);
assert.deepEqual(dry.average, flat);
assert.ok(dry.coverage.every(x => x === 128));

// Visual smoothing must preserve the position of the shoreline, and must
// leave the simulation's depth and elevation arrays entirely unchanged.
const water = grid(x => x > 0 ? 12 : 0);
const before = water.slice();
const wet = desertRelief({ nx, ny, cell, height: flat, water });
assert.deepEqual(water, before);
assert.ok(wet.coverage[mid] > 128 && wet.coverage[mid] < 192);
assert.ok(wet.coverage[mid + 1] > 192 && wet.coverage[mid + 1] < 255);
assert.equal(wet.coverage[mid - 5], 128);
assert.equal(wet.coverage[mid + 5], 255);

// A padded final row must preserve the channel's width and bearing in the
// aerial backdrop. Disconnected water should never be extrapolated.
const channel = grid((x, y) => y < cy && Math.abs(x - Math.round(y/4)) <= 5 ? 6 : 0);
const [origin, slope, radius] = channelProfile({ nx, ny, cell, water:channel });
assert.ok(Math.abs(origin - cell*(cx-cy/4)) < cell);
assert.ok(Math.abs(slope - .25) < .01);
assert.equal(radius, 5.5*cell);
channel.fill(0, (cy-6)*nx, (cy+6)*nx);
assert.deepEqual(channelProfile({ nx, ny, cell, water:channel }), [0,0,0]);
assert.deepEqual(channelProfile({ nx, ny, cell }), [0,0,0]);

// Sediment follows a dry valley floor without painting any water.
const height = grid((x, y) => .23 * Math.abs(x) - .033 * y);
const original = height.slice();
const valley = desertRelief({ nx, ny, cell, height });
assert.deepEqual(height, original);
assert.ok(valley.surface[mid] > height[mid] && valley.average[mid] > valley.surface[mid]);
assert.ok(valley.coverage.every(x => x <= 128));
assert.ok(valley.coverage[mid] < valley.coverage[mid + 12]);
assert.ok(valley.coverage[mid] < valley.coverage[mid - 12]);
assert.deepEqual(desertRelief({ nx, ny, cell, height }), valley);
console.log('Desert relief, shoreline and dry sediment checks passed.');
