#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
# folder area wrapper: the old one, and what the new folder drawer calls
LIM=12 p $S $OLD dis 142a6b6d8 2
LIM=140 p $S $OLD explain 142a69cc0
LIM=140 p $S $NEW explain 142de5879
