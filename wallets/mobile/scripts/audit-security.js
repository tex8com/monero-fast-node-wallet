#!/usr/bin/env node

const {spawnSync} = require('node:child_process');

// Keep the installed parser regression check independent of registry findings.
require('./test-braces-depth');

const audit = spawnSync('npm', ['audit', '--audit-level=moderate', '--json'], {
  cwd: require('node:path').join(__dirname, '..'),
  encoding: 'utf8',
});

if (!audit.stdout) {
  process.stderr.write(audit.stderr || 'npm audit produced no JSON output\n');
  process.exit(1);
}

const report = JSON.parse(audit.stdout);
if (
  audit.status !== 0 ||
  report.error ||
  report.metadata?.vulnerabilities?.total !== 0 ||
  !report.vulnerabilities ||
  Object.keys(report.vulnerabilities).length !== 0
) {
  process.stderr.write(audit.stderr || audit.stdout);
  process.exit(1);
}

console.log('npm audit passed without exceptions.');
