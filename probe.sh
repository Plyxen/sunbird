#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
echo "##### voice lines"; grep -h "voice controls" out/*.check | cut -c1-300
# user settings: is the setter still attributed to ops/settings.rs?
echo "##### NEW source grep"; $S $NEW source ops/settings.rs 2>&1 | cut -c1-60 | grep -n "14c669\|14c66f" 
echo "##### OLD source grep"; $S $OLD source ops/settings.rs 2>&1 | cut -c1-60 | grep -n "14b7001\|14b7000\|14b70b3"
echo "##### NEW source count"; $S $NEW source ops/settings.rs 2>&1 | wc -l
echo "##### OLD source count"; $S $OLD source ops/settings.rs 2>&1 | wc -l
echo "##### NEW setter loads .rs"; $S $NEW explain 14c669c00 2>&1 | grep -n "\.rs\|calls " | head -80
echo "##### OLD setter loads .rs"; $S $OLD explain 14b7001f0 2>&1 | grep -n "\.rs\|calls " | head -80
p $S $NEW strings "ops/settings.rs"
p $S $OLD strings "ops/settings.rs"
# guild icon
LIM=40 p $S $NEW explain 14e27f3aa
LIM=40 p $S $NEW explain 14e27f8b8
LIM=40 p $S $OLD explain 14e337343
LIM=60 p $S $NEW explain 14906f80d
LIM=60 p $S $OLD explain 1484bc317
LIM=40 p $S $NEW explain 148d851d8
LIM=40 p $S $OLD explain 148227530
