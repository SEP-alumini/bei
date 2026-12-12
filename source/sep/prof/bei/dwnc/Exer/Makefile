include $(SEPINC)/SEP.top

#------------------------------------------------------------------------------
#                             James Rickett
#------------------------------------------------------------------------------

SYSCALLS = read paper.ps print
RESDIR = ./Fig
HTMLDIR = .
RESULTSER = vconst vofz movie.up movie.down
UF77LIBS = ${BEILIBF} -lsepmath

Phase.x: phaseshift.o signum.o
Phasevofz.x: signum.o phasevofz.o

dn= >/dev/null
wiggle = Wiggle $(dn) transp=y yreverse=y poly=y
grey = Grey $(dn) gainpanel=all

spike.H:
	Spike n1=64 n2=64 nsp=3 k1=15,30,45 k2=16,32,48 d1=10 d2=10 >$@

modeled.H up.H: Phase.x spike.H
	<spike.H Phase.x nt=64 dt=0.01 adj=0 add=0 v=2000. movie=up.H >$@

imaged.H: modeled.H Phase.x
	<modeled.H Phase.x nz=64 dz=10 adj=1 add=0 v=2000. movie=down.H >$@

modvofz.H: Phasevofz.x spike.H
	<spike.H Phasevofz.x nt=64 dt=0.01 adj=0 add=0 v=2000. movie=up.vofz.H >$@

imgvofz.H: Phasevofz.x modvofz.H
	<modvofz.H Phasevofz.x nz=64 dz=10 adj=1 add=0 v=2000. movie=down.vofz.H >$@

%.v: %.H
	<$*.H $(wiggle) title=$* out=$@

${RESDIR}/vconst.v: spike.v modeled.v imaged.v
	vp_SideBySideAniso spike.v modeled.v imaged.v > $@

${RESDIR}/vofz.v: spike.v modvofz.v imgvofz.v
	vp_SideBySideAniso spike.v modvofz.v imgvofz.v >$@

${RESDIR}/movie.%.v: %.H %.P
	<$*.H Window n3=1 par=$*.P | $(grey) title=$* out=$@
	<$*.H $(grey) title=$* out=$@3

vofz.edit: FORCE
	${EDITOR} phasevofz.rt

movie.up.edit: FORCE
	${EDITOR} up.P

movie.down.edit: FORCE
	${EDITOR} down.P

clean: jclean

include $(SEPINC)/SEP.bottom
