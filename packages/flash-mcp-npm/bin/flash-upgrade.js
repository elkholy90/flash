#!/usr/bin/env node

const { runBinary } = require('./run-binary');

runBinary('flash-upgrade', 'flash-upgrade', process.argv.slice(2));
