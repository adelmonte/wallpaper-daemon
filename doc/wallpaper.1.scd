wallpaper(1)

# NAME
wallpaper - An Answer to your Wayland Wallpaper Woes

# SYNOPSIS
*wallpaper* <COMMAND>

# COMMANDS

*clear*
	Fills the specified outputs with the given color

*restore*
	Restores the last displayed image on the specified outputs

*clear-cache*
	Deletes the *wallpaper* cache directory

*img*
	Sends an image (or animated gif) for the daemon to display

*kill*
	Kills the daemon

*query*
	Asks the daemon to print output information (names and dimensions)

*about*
	Prints information regarding version and supported image formats

*help [COMMAND]*
	Print help or the help of the given command

# OPTIONS

*-h*, *--help*
	Print help (see a summary with '-h')

*-V*, *--version*
	Print  version

# DESCRIPTION
*wallpaper* is a wallpaper manager that lets you change what your monitors display as
a background by controlling the *wallpaper-daemon* at runtime.

It supports animated gifs and putting different stuff in different monitors. I
also did my best to make it as resource efficient as possible.

To start, begin by running *wallpaper-daemon*. That will set up the *wallpaper-daemon*.
Then, you can send images to be displayed with *wallpaper img*. To kill the daemon,
use *wallpaper kill*.

*Note that wallpaper only works in a compositor that implements the layer-shell
protocol*. Typically, _wlr-roots_ based compositors.

# FILES
*wallpaper* will create the following files in your system:
	- A socket in _${XDG_RUNTIME_DIR}/${WAYLAND_DISPLAY}-wallpaper-daemon.<specified
	namespace>.socket_,  or
	_/tmp/wallpaper/${WAYLAND_DISPLAY}-wallpaper-daemon.<specified namespace>.socket_, if
	$XDG_RUNTIME_DIR is not set.
	- Cache files in _$XDG_CACHE_HOME/wallpaper_ or _$HOME/.cache/wallpaper_ if
	  $XDG_CACHE_HOME does not exist. These are used to set the wallpaper to the
	  previous image when a monitor is (re)connected or turned on.

# SEE ALSO
*wallpaper-daemon*(1) *wallpaper-clear*(1) *wallpaper-img*(1) *wallpaper-kill*(1) *wallpaper-query*(1)
