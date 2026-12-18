#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
echo "##### fixed lines"; grep -h "voice controls\|user settings set\|server icon" out/*.check | cut -c1-300
# published column: small callers of rail()
LIM=80 p $S $NEW refs 149008036
LIM=80 p $S $OLD refs 14844b700
LIM=30 p $S $NEW dis 147c408f8 30
LIM=30 p $S $OLD dis 14724d9d8 30
# friend row: around the fw-name-{} load
p $S $NEW strings "fw-name-{}"
p $S $OLD strings "fw-name-{}"
