#!/usr/bin/env node

const { runBinary } = require('./run-binary');

runBinary('flash', 'flash CLI', process.argv.slice(2));
