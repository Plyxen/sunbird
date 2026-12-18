#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
ctx() { echo "##### ctx $1 $2 $3 ($4 before, $5 after)"; $S "$1" dis "$2" 4000 2>&1 | grep -i -B"$4" -A"$5" -m1 "$3" | cut -c1-150; }
# published column: the second small caller
LIM=30 p $S $NEW dis 147a3230e 30
LIM=30 p $S $NEW dis 147a2ccb7 30
LIM=20 p $S $NEW explain 147a3230e
LIM=20 p $S $NEW explain 147c408f8
# guild icon into_any
LIM=70 p $S $NEW dis 14906f80d 70
LIM=70 p $S $OLD dis 1484bc317 70
# friend row around the fw-name-{} load
ctx $NEW 1434032b5 15341EDD8 30 8
ctx $OLD 142ec8bd4 1519A5388 30 8
# member row
p $S $NEW strings "member-{}-{}"
p $S $OLD strings "member-{}-{}"
# server list entry drawer
LIM=170 p $S $NEW dis 142dc3d20 170
LIM=170 p $S $OLD dis 142a4ce1b 170
