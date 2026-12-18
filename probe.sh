#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
# folder area wrapper: the old one, then the new drawer's small callees
LIM=70 p $S $OLD dis 1429ed016 70
LIM=6 p $S $OLD explain 1429ed016
for a in $($S $NEW explain 142de5879 2>&1 | awk '/calls 0x142[de]/ && $3+0 < 800 {print substr($2,3,9)}' | sort -u); do
  $S $NEW explain "$a" 2>&1 | head -1
done
