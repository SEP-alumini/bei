### Makefile for GP210 Homework 4
###  due Monday 27 October
###
### TA James Rickett (james@sep)

include $(SEPINC)/SEP.top

SYSCALLS = edit.paper edit.kirchfast
RESDIR = ./Fig
HTMLDIR = .
RESULTSER = migmodel velgulf Gulfmig
RESULTSNR = answer1 answer2
UF77LIBS = ${BEILIBF}

point.H: Makefile
	Spike n1=128 n2=32 n3=1 d1=0.01 d2=100.0 label1='sec' label2='meters' \
	k1=31,32,33,63,64,65,95,96,97 k2=16,16,16,16,16,16,16,16,16 k3=1 \
	mag=1,2,1,1,2,1,1,2,1 nsp=9 > point.H
#	Spike n1=64 n2=32 n3=1 d1=0.02 d2=100.0 label1='sec' label2='meters' \
#	k1=15,16,17,31,32,33,47,48,49 k2=16,16,16,16,16,16,16,16,16 k3=1 \
#	mag=1,2,1,1,2,1,1,2,1 nsp=9 > point.H
#	Spike n1=64 n2=32 n3=1 d1=0.01 d2=40.0 label1='sec' label2='meters' \
#	k1=16,32,48 k2=16,16,16 k3=1 \
#	mag=1,1,1 nsp=3 > point.H

velmodel.H: Vel.x point.H
	Vel.x vwater=4000. alpha=0. twater=0. < point.H > $@

Kapp.x: kirchfast.o

edit.paper: FORCE
	${EDITOR} paper.tex

dn = >/dev/null
wiggle = Wiggle transp=y yreverse=y $(dn)
grey = Grey label1="time (s)" label2="x (m)" title=" " $(dn)

${RESDIR}/migmodel.v: point.H Kapp.x velmodel.H
	Kapp.x adj=1 < point.H vel=velmodel.H > mig.H
	$(wiggle) title="Migration impulse response" < mig.H out=happy.v 
	Kapp.x adj=0 < point.H vel=velmodel.H > model.H
	$(wiggle) title="Diffraction modeling impulse response" < model.H out=sad.v
	Window f3=8 n3=1 < mig.H > mig45.H
	Window f3=8 n3=1 < model.H > model45.H
	$(wiggle) pclip=98 title="Migration" <mig45.H out=mig45.v
	$(wiggle) pclip=98 title="Diffraction" <model45.H out=model45.v
	vp_SideBySideAniso mig45.v model45.v > $@

migmodel.edit: FORCE
	${EDITOR} kirchfast.rt

# preprocessing
gulflowb.H:
	Window f2=199 n2=400 n1=512 < Gulfnear.HH |\
	Bandpass flo=10. fhi=50. | Tpow tpow=0.5 > gulflowb.H

# migration
Gulfmig.H: Kapp.x velgulf.H gulflowb.H
	Kapp.x adj=1 istart=5 iend=85 iangle=10 < gulflowb.H vel=velgulf.H > $@

# build Gulfmig figure
${RESDIR}/Gulfmig.v: Gulfmig.H select.P
	Window par=select.P n3=1 < Gulfmig.H | $(grey) out=$@
	< Gulfmig.H $(grey) gainpanel=every out=$@3

# build velmodel figure
${RESDIR}/velgulf.v: velgulf.H
	Graph plotfat=6 titlefat=8 labelfat=6 labelsz=10 titlesz=14 transp=y yreverse=y label1="time (s)" label2="velocity (m/s)" title="Velocity function" < velgulf.H out=$@ $(dn)

# build rms velocity function from parameters
velgulf.H: gulflowb.H Vel.x velpar.P
	Vel.x par=velpar.P < gulflowb.H > velgulf.H

Gulfmig.edit: FORCE
	${EDITOR} select.P

velgulf.edit: FORCE
	xtpanel -file velpar.xtp

#------------------------------------------------------------------------------
#  For cleaning up

clean: jclean
	@touch something~ @something.kmo
	@$(RM) *~ *.kmo

include $(SEPINC)/SEP.bottom
