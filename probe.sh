#!/bin/sh
# Temporary probes for the fork check. Not part of any pull request.
S=target/release/sigscan
NEW=app/2.0.101652/files/Discord.exe
OLD=app/2.0.101321/files/Discord.exe
p() { echo "##### $*"; "$@" 2>&1 | head -n "${LIM:-60}"; }
echo "##### CHECK OLD"; cut -c1-400 out/2.0.101321.check
echo "##### CHECK NEW"; cut -c1-400 out/2.0.101652.check
# voice controls
p $S $NEW strings "leave voice"
p $S $OLD strings "leave voice"
p $S $NEW refs 145b0b32c
p $S $OLD refs 14552fb90
LIM=120 p $S $NEW explain 145b0b32c
LIM=120 p $S $OLD explain 14552fb90
# user settings
p $S $NEW source ops/settings.rs
p $S $OLD source ops/settings.rs
LIM=30 p $S $NEW explain 14c669c00
LIM=30 p $S $OLD explain 14b7001f0
# guild icon
p $S $NEW strings "discord_desktop_base::features_ui::guild_icon::GuildIcon"
p $S $OLD strings "discord_desktop_base::features_ui::guild_icon::GuildIcon"
p $S $NEW source view-rules/src/guild_acronym.rs
p $S $OLD source view-rules/src/guild_acronym.rs
