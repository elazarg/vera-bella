#!/usr/bin/env node
import assert from 'node:assert/strict';
import { hourOfDay } from '../render/js/sun.js';

const noon = {jd0:2429766.958333, lon:4.01624, utc_offset_h:1};
assert.equal(hourOfDay(noon,0),'12:00 UT+1');
assert.equal(hourOfDay(noon,479.99),'12:07 UT+1');
assert.equal(hourOfDay(noon,480),'12:08 UT+1');
assert.equal(hourOfDay(noon,2400),'12:40 UT+1');
assert.equal(hourOfDay(noon,43200),'00:00 UT+1');
assert.equal(hourOfDay({jd0:2451545.5, utc_offset_h:-3.5},0),'20:30 UT−3.5');
assert.equal(hourOfDay({jd0:2451545.5, lon:-15},0),'23:00 local mean');
assert.equal(hourOfDay({jd0:2451545.5},0),'');
assert.equal(hourOfDay(undefined,0),'');
console.log('test-sun: rounded date, minute, midnight, time zone and local mean passed');
