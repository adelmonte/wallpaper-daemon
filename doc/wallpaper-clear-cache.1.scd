wallpaper-clear-cache(1)

# NAME
wallpaper-clear-cache

# SYNOPSIS
*wallpaper clear-cache*

# OPTIONS

*-h*, *--help*
	Print help (see a summary with '-h')

# DESCRIPTION

Deletes the *wallpaper* cache directory.

The cache resides at _$XDG_CACHE_HOME/wallpaper_ or _$HOME/.cache/wallpaper_
if $XDG_CACHE_HOME does not exist. In this directory, we create another
directory corresponding to *wallpaper*s current version number. In there, we have
files that cache the last displayed image and animation frames for animated
wallpapers. There is one file per output.

Note that *wallpaper* will automatically delete any files and directories in 
_$XDG_CACHE_HOME/wallpaper_ that do not correspond to the exact current *wallpaper*
version number. This is to ensure we only keep cache files for the latest
*wallpaper* version.

# SEE ALSO
*wallpaper-img*(1)
