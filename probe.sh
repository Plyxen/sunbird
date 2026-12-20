#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
E=$1
echo "#### check"
$S "$E" check --only "target context menus" 2>&1 | cut -c1-4000
for key in SERVER_FOLDER_SETTINGS folder-settings; do
   echo "#### strings $key"
   $S "$E" strings "$key" 2>&1 | cut -c1-220 | head -12
done
fns=$($S "$E" strings SERVER_FOLDER_MARK_AS_READ 2>&1 | sed -n 's/.*in fn \(0x[0-9a-f]*\) .*/\1/p' | sort -u)
for fn in $fns; do
   echo "#### explain $fn"
   $S "$E" explain "$fn" 2>&1 | cut -c1-200 | head -80
   echo "#### ops $fn"
   $S "$E" ops "$fn" 420 2>&1 | cut -c1-160
done
