include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lseplib ${VPLOTLIBF}
UF90LIBS = ${BEILIB90} ${VPLOTLIBF90}
raster2vplot = Byte qclip=100 | Ta2vplot fastplot=20
wiggle =  Wiggle yreverse=1 transp=y pclip=100 fastplot=20
RESULTSER = dip90

default: view

a.v : a.H 
	<a.H ${wiggle} > junk.H out=a.v

b.v : b.H 
	<b.H ${wiggle} > junk.H out=b.v

${RESDIR}/dip90.v :	7ab.v 7c.v 7d.v 
	vp_SideBySideAniso 7c.v 7d.v > junk.v
	vp_OverUnderAniso 7ab.v junk.v > ${RESDIR}/dip90.v

7ab.v : 7ab.x 
	7ab.x top=3.2 c1=.9 c2=6.8 
	<7ab.v vppen xscale=.57 yscale=1.2> junk
	cp junk 7ab.v

%.v :	%.H 
	< $*.H ${raster2vplot} > junk.H out=$*.v

a.H b.H : 3 syn.p
	-/bin/rm a.H b.H
	3 par=syn.p a.H=a.H b.H=b.H > 3.H

7c.H: 7c.x
	-/bin/rm plot7c
	7c.x - > 7c.H

7d.H: 7d.x
	-/bin/rm plot7d
	7d.x - > 7d.H

clean: jclean
	@-touch junk.f junk.o core junk Hjunk junk.v junk.H
	@-/bin/rm *.f *.o core Hjunk *.v *.H
	@-/bin/rm junk*
	@-/bin/rm -f 3 7ab.x 7c.x 7d.x

include ${SEPINC}/SEP.bottom













