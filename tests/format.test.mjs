import test from 'node:test';
import assert from 'node:assert/strict';
import {bytes,percent,clock,validHttp,remaining} from '../src/format.mjs';
test('units and zero capacity',()=>{assert.equal(bytes(1024),'1.0 KiB');assert.equal(bytes(0),'0 B');assert.equal(percent(1,0),0);assert.equal(percent(120,100),100);});
test('timer is deadline-based and cannot go negative',()=>{assert.equal(clock(61),'01:01');assert.equal(clock(-1),'00:00');assert.equal(remaining({minutes:25,deadline:1000},2000),0);assert.equal(remaining({minutes:25,deadline:null},2000),1500);});
test('endpoint validation rejects credentials and non HTTP URLs',()=>{assert.equal(validHttp('http://localhost:3000/health'),true);assert.equal(validHttp('https://user:pass@example.com'),false);assert.equal(validHttp('file:///etc/passwd'),false);});
