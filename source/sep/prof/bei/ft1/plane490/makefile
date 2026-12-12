include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lbeiops -lgemops -lsep2df90
UF90LIBS = ${BEILIB90} -lgeef90 -lsep2df90
RESULTSER = plane490
##define RASTER Byte | Ta2vplot wheretitle=t wherexlabel=b titlesz=14 titlefat=4 labelsz=10 labelfat=2
raster = Byte pclip=100| Ta2vplot wheretitle=t wherexlabel=b titlesz=18 Xtitlefat=4 labelsz=12 Xlabelfat=2

data = ../../Data/alaska.H

default : view

${RESDIR}/plane490.v : left.v rite.v
	vp_SideBySideAniso left.v rite.v > ${RESDIR}/plane490.v

left.v: tx.v fx.v
	vp_OverUnderAniso tx.v fx.v > left.v

rite.v: tk.v fk.v
	vp_OverUnderAniso tk.v fk.v > rite.v

tx.v: 2Dfttest.x smo.H
	2Dfttest.x sig1=0 sig2=0 < smo.H >junk.H
	<junk.H ${raster} title="p(t,x)" label1="sec" label2="km" out=tx.v > tx.V

tk.v: 2Dfttest.x
	2Dfttest.x sig1=0 sig2=-1 < smo.H >junk.H
	<junk.H ${raster} title="P(t,k\s60 \_x\^\s100 )" label1="sec" label2="1/[km]" out=tk.v > tk.V

fx.v: 2Dfttest.x
	2Dfttest.x sig1=1 sig2=0 < smo.H >junk.H
	<junk.H ${raster} title="P(\F10 w\F3 ,x)" label1="1/[sec]" label2="km" out=fx.v > fx.V

fk.v: 2Dfttest.x
	2Dfttest.x sig1=1 sig2=-1 < smo.H >junk.H
	<junk.H ${raster} title="P(\F10 w\F3 ,k\s60 \_x\^\s100 )" label1="1/[sec]" label2="1/[km]" out=fk.v > fk.V

smo.H:	${data}
	<${data} Smooth rect1=2 > smo.H

clean : jclean

include ${SEPINC}/SEP.bottom
