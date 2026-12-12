### Makefile for GP210 Homework 1
###  due Monday 6 October
###
### TA James Rickett (james@sep)

# include SEP rules
include ${SEPINC}/SEP.top

# subroutine libraries to link f77 (ratfor) with
UF77LIBS = ${BEILIBF} 
UVIEWFLAGS = numcol=256

# define nearby directories
RESDIR = ./Fig
DATADIR = /james/DATA/BEI
HTMLDIR = .

# define figures
RESULTSER = movie cmpMovie realisticMovie SAGAMovie permaMovie kiloseisMovie

# Useful macro
grey = Grey >/dev/null

# Rules to build binaries
Synmarine.x : synmarine.o
Synmarine1.x : synmarine1.o
Syncmp.x : syncmp.o

# Rules for building figures...

${RESDIR}/movie.v: Synmarine.x
	Synmarine.x  nh=40 ny=40 | Smooth rect1=4 > junk1.H
	< junk1.H Window n3=1 | ${grey} title="common shot gather" out=$@
	< junk1.H ${grey} title="common shot gather" out=$@3

${RESDIR}/cmpMovie.v: Synmarine1.x
	Synmarine1.x nh=40 ny=40 | Smooth rect1=4 > junk1.H
	< junk1.H Window n3=1 | ${grey} title="common CMP gather" out=$@
	< junk1.H ${grey} title="common CMP gather" out=$@3

${RESDIR}/realisticMovie.v: Syncmp.x complex.par
	Syncmp.x  nh=40 ny=40 par=complex.par | Smooth rect1=4 > junk1.H
	< junk1.H Window n3=1 | ${grey} out=$@ title="common CMP gather"
	< junk1.H ${grey} out=$@3

${RESDIR}/SAGAMovie.v:
	<${DATADIR}/saga.HH Window n3=1 | ${grey} transp=n max2=3 d1=-0.05  \
	o1=2.67 label2="Time (sec)" label1="Offset (km)" title=" " out=$@
	<${DATADIR}/saga.HH ${grey} transp=n max2=3 d1=-0.05  \
	o1=2.67 label2="Time (sec)" label1="Offset (km)" title=" " out=$@3

${RESDIR}/permaMovie.v:
	<${DATADIR}/perma.HH Window n3=1 | ${grey} transp=n d2=0.004 o1=-1.18 \
	d1=0.05 label2="Time (sec)" label1="Offset (km)" title=" " out=$@
	<${DATADIR}/perma.HH ${grey} transp=n d2=0.004 o1=-1.18 \
	d1=0.05 label2="Time (sec)" label1="Offset (km)" title=" " out=$@3

${RESDIR}/kiloseisMovie.v:
	<${DATADIR}/kiloseis.HH Window n3=1 | ${grey} transp=n d1=0.0067 \
	o1=0.25 o2=0.256 d2=0.006 max2=3.0 max1=3.0 label2="Time (sec)" \
	label1="Offset (km)" title=" " out=$@
	<${DATADIR}/kiloseis.HH ${grey} transp=n d1=0.0067 \
	o1=0.25 o2=0.256 d2=0.006 max2=3.0 max1=3.0 label2="Time (sec)" \
	label1="Offset (km)" title=" " out=$@3

# Other misc rules
clean: jclean

restore_orig: 
	/bin/cp Synmarine.rs Synmarine1.rs
	/bin/cp synmarine.rt synmarine1.rt

default : view

# More SEP rules
include ${SEPINC}/SEP.bottom






