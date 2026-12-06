#!/usr/bin/env node

const { runBinary } = require('./run-binary');

runBinary('flash-mcp', 'flash-mcp', process.argv.slice(2));
