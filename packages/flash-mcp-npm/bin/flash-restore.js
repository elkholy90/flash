#!/usr/bin/env node

const { runBinary } = require('./run-binary');

runBinary('flash-restore', 'flash-restore', process.argv.slice(2));
