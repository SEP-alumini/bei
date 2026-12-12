include $(SEPINC)/SEP.top

#------------------------------------------------------------------------------
#                             James Rickett
#------------------------------------------------------------------------------

RESULTSER = input3D mig3Dorig mig3Dimprov 
RESULTSCR = unmigsalt
RESDIR = ./Fig
HTMLDIR = .
UF77LIBS = ${IEILIBF} ${BEILIBF} ${GEELIBF} 
SINGLE = yes

Helimigorig.x: helimigorig.o chelidiv.o chelicon.o crosskolmog.o
Helimigimprov.x: helimigimprov.o chelidiv.o chelicon.o crosskolmog.o

spike = Spike d1=.008 n1=48 

input3D.H: Dipfilter.x dip.P
	$(spike) d1=.008 d2=20. d3=20. n2=32 n3=28 nsp=2 mag=0.5,1 \
	k1=20,40 k2=16,16 k3=14,14 |\
	Smooth rect1=2 rect2=2 |Transp plane=23 | Smooth rect2=2 |\
	Transp plane=23  | $(dipfilter) v=1500 dim=3 >$@

vel.H:
	$(spike) n2=1 n3=1 | Tpow tpow=1 | Add scale=1000 | Add add=1000 >$@

mig3D%.H: input3D.H Helimig%.x vel.H
	time <input3D.H /biondo/bin/${MTYPE}/Transf f_min=5 |\
	Helimig$*.x  vel=vel.H  dz=.008 |Transp plane=13 >$@

${RESDIR}/input3D.v: input3D.H
	<input3D.H $(taplot) out=$@.T@ >${RESDIR}/input3D.T
	<${RESDIR}/input3D.T $(cubeplot) frame1=40 frame2=16 frame3=14 out=$@ 

${RESDIR}/mig3D%.v: mig3D%.H
	<mig3D$*.H $(taplot) out=$@.T@ >${RESDIR}/mig3D$*.T
	<${RESDIR}/mig3D$*.T $(cubeplot) frame1=31 frame2=16 frame3=14 out=$@


########################
## Real dataset
########################

Salt.HH: Dipfilter.x
	Window n1=1000 f2=100 n2=100 n3=110 < /net/kana/data_3d/ocean_bottom_gulf.dmo_data.H > small_data.H
	Bandpass flo=0 fhi=55 < small_data.H > bp.H
	Window j1=2 n1=500 < bp.H > sbp.H
	Dipfilter.x par=saltdip.P < sbp.H > $@

${RESDIR}/unmigsalt.v: Salt.HH
	<Salt.HH $(taplot) out=$@.T@ >${RESDIR}/unmigsalt.T
	<${RESDIR}/unmigsalt.T $(cubeplot) frame1=250 frame2=75 frame3=95 out=$@ 

%.view: ${RESDIR}/%.T FORCE
	Rickmovie <${RESDIR}/$*.T $(dn)

# syscalls
SYSCALLS = rickmovie.instructions read print paper.ps

rickmovie.instructions: FORCE
	more /usr/local/src/our/sep-distr/graphics/RickMovie/help.c

input3D.edit: FORCE
	${EDITOR} dip.P

mig3Dimprov.edit: FORCE
	${EDITOR} helimigimprov.rt

transf = /biondo/bin/SGI64/Transf
dipfilter = Dipfilter.x par=dip.P
taplot = Taplot gainpanel=all
dn = >/dev/null
cubeplot = Cubeplot $(dn) title=' ' label2=CDP_X label3=CDP_Y label1=time
tube = tube numcol=256 pixmaps=y

clean: jclean
	@$(RM) *_picks

include $(SEPINC)/SEP.bottom
