#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
E=$1
for key in SERVER_FOLDER_MARK_AS_READ SERVER_FOLDER_SETTINGS DELETE_FOLDER SERVER_FOLDER_COLLAPSE_ALL; do
   echo "#### strings $key"
   $S "$E" strings "$key" 2>&1 | cut -c1-220 | head -30
done
echo "#### check"
$S "$E" check --only "target context menus" 2>&1 | cut -c1-4000
fns=$($S "$E" strings SERVER_FOLDER_MARK_AS_READ 2>&1 | sed -n 's/.*in fn \(0x[0-9a-f]*\) .*/\1/p' | sort -u)
for fn in $fns; do
   echo "#### explain $fn"
   $S "$E" explain "$fn" 2>&1 | cut -c1-200 | head -260
   echo "#### ops $fn"
   $S "$E" ops "$fn" 900 2>&1 | cut -c1-160
done
