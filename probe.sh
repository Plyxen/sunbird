#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
E=$1
echo "#### check"
$S "$E" check --only "target context menus" 2>&1 | cut -c1-4000
