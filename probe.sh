#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
ctx() { echo "##### ctx $1 $2 $3 ($4 before, $5 after)"; $S "$1" dis "$2" 6000 2>&1 | grep -i -B"$4" -A"$5" -m1 "$3" | cut -c32-110; }
echo "##### changed lines"; grep -h "server icon\|server folders\|folder t\|selected server\|published column\|member \|friend row" out/*.check | cut -c1-420
# friend row: further back from the fw-name-{} load, and on to the name's child
ctx $NEW 1434032b5 15341EDD8 150 70
ctx $OLD 142ec8bd4 1519A5388 0 60
# member rows around the template load
ctx $NEW 14cf14208 157783B62 60 40
ctx $NEW 14cf198e7 157783B62 40 30
ctx $NEW 14ea969bd 157D5543C 40 30
ctx $OLD 14f4dd4f9 1566E5A8C 40 30
p $S $NEW strings "rail-folder"
p $S $OLD strings "rail-folder"
