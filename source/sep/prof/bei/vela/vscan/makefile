include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
UTUBEFLAGS = -geometry 700x700
RESULTSER = velvel mutvel slowfit wgstack agcstack rufsmo vrmsint

ta2vplot = Ta2vplot title=" " > /dev/null

inter = ../../Inter
midpts = ../../Data/midpts.HH

default: view

#  I M P O R T A N T   Chapter dwnc requires us to "make goodies".
#
#	We should abandon those goodies that are not needed elsewhere.
goodies: ${patsubst %,${inter}/%.H, agcstack bestslow bestint}

${inter}/%.H : %.H
	Cp $*.H ${inter}/$*.H out=stdout

${RESDIR}/wgstack.v : wgstack.H 
	<wgstack.H Byte | ${ta2vplot} title=Stack  out=${RESDIR}/wgstack.v

${RESDIR}/agcstack.v ${RESDIR}/agcstack.v3 : agcstack.H  ${RESDIR}/wgstack.v
	<   agcstack.H Byte |${ta2vplot} title="AGC Stack" out=${RESDIR}/agcstack.v
	vp_Movie ${RESDIR}/wgstack.v ${RESDIR}/agcstack.v>${RESDIR}/agcstack.v3


garg = min2=0.333 max2=0.714 pad=0 fastplot=21 transp=y yreverse=y title=" "
${RESDIR}/slowfit.v: veltran.H slowfit.H velodd.H equation.H Vint2rms.x
	<veltran.H	Byte  > junk.A; <junk.A	${ta2vplot} out=veltrn.v
	<velodd.H	Byte  > junk.A; <junk.A	${ta2vplot} out=velodd.v
	<equation.H Graph ${garg} axiscol=0            out=reg.v  >/dev/null
	<slowfit.H Vint2rms.x slow=1 inverse=1|Vint2rms.x slow=1 inverse=0>good.H
	<   good.H  Graph ${garg} axiscol=7            out=slow.v  >/dev/null
	<equation.H Graph ${garg} axiscol=0 plotcol=0 plotfat=7  out=fatreg.v  >/dev/null
	<   good.H  Graph ${garg} axiscol=7 plotcol=0 plotfat=7  out=fatslow.v  >/dev/null
	vp_Overlay veltrn.v fatslow.v slow.v fatreg.v reg.v > linvel.v
	vp_Overlay velodd.v fatslow.v slow.v fatreg.v reg.v > linodd.v
	vp_SideBySideAniso linvel.v linodd.v > junk.v
	<junk.v  vppen vpstyle=n txscale=1.5 > ${RESDIR}/slowfit.v 

${RESDIR}/mutvel.v: mutter.H veltran.H
	<mutter.H	Byte  > mutter.A
	<veltran.H	Byte  > veltran.A
	<mutter.A	${ta2vplot}  out=mut.v
	<veltran.A	${ta2vplot}  out=vel.v
	vp_SideBySideAniso  mut.v vel.v > junk.v
	<junk.v  vppen vpstyle=n txscale=1.5 > ${RESDIR}/mutvel.v 

dotvel = gaineach=0 dots=0 seemean=1 strings=0 constsep=1 overlap=6. transp=1 title=" " label1=" "
${RESDIR}/velvel.v :  Velmod.x  Veltran.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1. > mod.H
	<mod.H   Veltran.x conj=0 > dat.H
	<dat.H   Veltran.x conj=1 > mod2.H
	<mod2.H  Veltran.x conj=0 > dat2.H
	<mod.H   Dots ${dotvel} > junk1.H out=mod.v
	<dat.H   Dots ${dotvel} > junk1.H out=dat.v
	<mod2.H  Dots ${dotvel} > junk1.H out=mod2.v
	<dat2.H  Dots ${dotvel} > junk1.H out=dat2.v
	vp_SideBySideAniso mod.v  dat.v  > top.v
	vp_SideBySideAniso mod2.v dat2.v > bot.v
	vp_OverUnderAniso top.v bot.v > junk.v
	<junk.v  vppen vpstyle=n txscale=1.5 > ${RESDIR}/velvel.v

cdp.H :   ${midpts}
	< ${midpts} Window n3=1 > cdp.H

mutter.H :  cdp.H Mutter.x
	<  cdp.H  Mutter.x tp=.150 > mutter.H

veltran.H: mutter.H Veltran.x     veltran.p
	<  mutter.H Veltran.x par=veltran.p conj=1 >  veltran.H

slowfit.H equation.H: veltran.H               Slowfit.x
	Zero equation.H
	<veltran.H Smooth rect1=20 absval=1 | Slowfit.x > slowfit.H

velodd.H : veltran.H
	<veltran.H Smooth absval=1 rect2=10 diff2=1 tridiag=1 > junk.H
	<junk.H Smooth rect1=20> velodd.H

svcube.H: ${midpts}               Veltran.x     veltran.p
	< ${midpts} Window j3=24 |Veltran.x par=veltran.p >  svcube.H

region.H: svcube.H
	< svcube.H  Smooth absval=1 sum3=1 > region.H

bestslow.H : region.H Vint2rms.x                   Slowfit.x
	<    region.H  Smooth rect1=10 | Slowfit.x > ruff.H
	<ruff.H Vint2rms.x slow=1 inverse=1|Vint2rms.x slow=1 inverse=0>bestslow.H

bestint.H : bestslow.H Vint2rms.x
	<   bestslow.H Vint2rms.x slow=1 inverse=1 > bestint.H

wgstack.H : ${midpts} Stack1.x         bestslow.H 
	<   ${midpts} Stack1.x slowfit=bestslow.H mute=1 |Window > wgstack.H

agcstack.H : wgstack.H
	<    wgstack.H Smooth rect1=125 agc=1 > agcstack.H

graph = Graph label2=km/s transp=1 yreverse=1 > /dev/null
${RESDIR}/rufsmo.v :	 slowfit.H Invert.x Vint2rms.x
	cp slowfit.H myslow.H
	<myslow.H Invert.x > myfit.H
	echo title=RMS_velocity label2=km/s>> myfit.H
	<myfit.H Vint2rms.x slow=0 inverse=1 par=vrmsint.p > myint.H
	<myint.H Vint2rms.x slow=0 inverse=0 par=vrmsint.p > alsorms.H
	<myfit.H                                   ${graph} out=rufrms.v
	Merge axis=2 space=n alsorms.H myfit.H > both.H
	<both.H                                    ${graph} out=rerms.v
	vp_SideBySideAniso rufrms.v rerms.v > junk.v
	<junk.v  vppen vpstyle=n txscale=1.5 > ${RESDIR}/rufsmo.v

${RESDIR}/vrmsint.v :	 slowfit.H Invert.x  Vint2rms.x vrmsint.p
	cp slowfit.H myslow.H
	<myslow.H Invert.x > myfit.H
	echo title=RMS_velocity label2=km/s>> myfit.H
	<myfit.H Vint2rms.x slow=0 inverse=1 par=vrmsint.p > myint.H
	<myint.H Vint2rms.x slow=0 inverse=0 par=vrmsint.p > alsorms.H
	<myint.H                                   ${graph} out=${RESDIR}/vrmsint.v

# Not stable enough to keep in chapter.
#${RESDIR}/vstack.v : vstack.H
#	<          vstack.H Smooth rect1=15 rect2=4 > junk.H
#	          <junk.H Contour nc=8 title=" " >/dev/null out=${RESDIR}/vstack.v
#
#vstack.H: svcube.H                           Slowfit.x
#	Zero equation.H
#	<svcube.H Smooth rect1=20 absval=1 | Slowfit.x | Window > vstack.H

clean: jclean

include ${SEPINC}/SEP.bottom
