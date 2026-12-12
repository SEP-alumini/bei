include ${SEPINC}/SEP.top
HARDCOPY =
UF77LIBS = -lvplotf90 -lvplot ${BEILIB}
UF90LIBS = ${BEILIB} -lvplotf90 -lvplot

nmolist = boxmo0 boxmo1 trimo0 trimo1
miglist = migalias aamod aad0 aad1 aad1h aamig2 aamig0
vellist = aacdp  aavel0  aavel1 velsmear adataavel
tralist = nmotraj croshyp

#RESULTSER = oversamp ${nmolist} ${miglist} ${vellist} ${tralist}
RESULTSER = oversamp boxmo0 boxmo1 trimo0 trimo1 migalias aamod aad0 aad1 aad1h aamig2 aamig0 aacdp aavel0 aavel1 velsmear adataavel nmotraj croshyp

plot =	Wiggle pclip=100 zplot=2.
dotvel = gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=6. transp=1 title=" " label1=" "
dotsamp = gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=1.2 transp=1 title=" " label1=" " connect=3


default: view

#FRAME = xll=1.8 yll=.1 xur=12.5 yur=10.1
frame = crowd2=.96 crowd1=.80
${RESDIR}/oversamp.v : oversamp.p Oversamp.x Localav.x 
	Spike  par=oversamp.p  n2=1 > model.H
	< model.H Oversamp.x j2=50 n2=500> dense.H
	< dense.H Localav.x  j2=50 > spars.H
	< dense.H Byte pclip=100  > dense.A
	< dense.A Ta2vplot  ${frame} > dense.V out=dense.v
#	< dense.H Dots ${dotsamp}    > dense.V out=dense.v
	< spars.H Dots ${dotsamp}    > spars.V out=spars.v  overlap=5.0
	vp_SideBySideAniso dense.v spars.v  > ${RESDIR}/oversamp.v


${RESDIR}/aacdp.v:  Velmod3.x Veltran.x
	Velmod3.x nt=75 nx=20 nx=30 ns=35 xmin=.2 > mod.H
	<mod.H   Veltran.x adj=0 antialias=1 psun=1> dat.H
	<dat.H   Dots ${dotvel} > junk1.H out=${RESDIR}/aacdp.v

${RESDIR}/aavel%.v :  Velmod.x Veltran.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1. > mod.H
	<mod.H   Veltran.x adj=0 psun=1 antialias=$* > dat.H
	<dat.H   Veltran.x adj=1 psun=1 antialias=$* > mod2.H
	<mod2.H  Veltran.x adj=0 psun=1 antialias=$* > dat2.H
	<mod.H   Dots ${dotvel} > junk1.H out=mod.v
	<dat.H   Dots ${dotvel} > junk1.H out=dat.v
	<mod2.H  Dots ${dotvel} > junk1.H out=mod2.v
	<dat2.H  Dots ${dotvel} > junk1.H out=dat2.v
	vp_SideBySideAniso mod.v  dat.v  > top.v
	vp_SideBySideAniso mod2.v dat2.v > bot.v
	vp_OverUnderAniso top.v bot.v         > ${RESDIR}/aavel$*.v

${RESDIR}/adataavel.v :  Velmod.x Veltran.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1. > mod.H
	<mod.H   Veltran.x adj=0 psun=1 antialias=0 > dat.H
	<dat.H   Veltran.x adj=1 psun=1 antialias=1 > mod2.H
	<mod2.H  Veltran.x adj=0 psun=1 antialias=1 > dat2.H
	<mod.H   Dots ${dotvel} > junk1.H out=mod.v
	<dat.H   Dots ${dotvel} > junk1.H out=dat.v
	<mod2.H  Dots ${dotvel} > junk1.H out=${RESDIR}/adataavel.v

${RESDIR}/velsmear.v :  Velmod.x Veltran.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1.   > mod.H
	<mod.H   Veltran.x adj=0 psun=0 antialias=1 > dat.H
	<dat.H   Veltran.x adj=1 psun=0 antialias=1 > mod2.H
	<mod.H   Dots ${dotvel} > junk1.H out=mod.v
	<dat.H   Dots ${dotvel} > junk1.H out=dat.v
	<mod2.H  Dots ${dotvel} > junk1.H out=mod2.v
	vp_SideBySideAniso mod2.v dat.v  > ${RESDIR}/velsmear.v

${RESDIR}/veliter.v : Velmod.x Veliter.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1. > mod.H
	Zero mod.H dat.H
	<mod.H Veliter.x niter=10
	<mod.H Byte pclip=100 > mod.A
	<dat.H Byte pclip=100 > dat.A
	Merge axis=2 mod.A dat.a > merge.A
	Animator < merge.A


data.H : /q2/wz/wz.27.H
	</q2/wz/wz.27.H Window n1=1000 n2=65 | Tpow tpow=2.0> data.H

movie : veltran.H
	<veltran.H Byte pclip=100 > byte.H
	<byte.H Animator
#	<byte.H Ta2vplot > junk.H
#	<junk.H Tube

#DOTGATH = gaineach=0 yreverse=1 title=" " labels=Model::::::Synthe-:"tic data"::::::Stack label1=" " transp=1
dotgath = gaineach=0 title=" " labels=Model::::::"Synthetic data":::::::Stack label1=" " transp=1
${RESDIR}/%.v : box.p Stack.x %.p #if exist %.p and not cando %.H
	Spike  par=box.p  n2=1                                       > model.H
	< model.H Stack.x adj=0 par=box.p par=$*.p $*=1| Scale axis=12 > gather.H
	<gather.H Stack.x adj=1           par=$*.p $*=1| Scale axis=1  > stack.H
	< model.H Scale                                              > zero.H
	Merge axis=2 space=n model.H zero.H gather.H zero.H stack.H  > merge.H
	<merge.H Dots par=box.p ${dotgath} par=$*.p > junk.H out=${RESDIR}/$*.v

aamod.H aad0.H aad1.H aad1h.H : Image.x Aamig.x aamod.p Halfdif.x
	         Image.x par=aamod.p                  > aamod.H
	<aamod.H   Aamig.x adj=0 antialias=0       > aad0.H
	<aamod.H   Aamig.x adj=0 antialias=1       > aad1.H
	<aad1.H    Halfdif.x adj=0                 > aad1h.H

aamig2.H aamig0.H : aad1h.H Halfdif.x
	<aad1h.H Halfdif.x adj=1 | Aamig.x adj=1 antialias=2 > aamig2.H
	<aad1h.H Halfdif.x adj=1 | Aamig.x adj=1 antialias=0 > aamig0.H

${RESDIR}/migalias.v: ${RESDIR}/aamod.v ${RESDIR}/aad1h.v ${RESDIR}/aamig2.v ${RESDIR}/aamig0.v
	vp_SideBySideAniso ${RESDIR}/aamod.v ${RESDIR}/aad1h.v    >junk1.v
	vp_SideBySideAniso ${RESDIR}/aamig2.v ${RESDIR}/aamig0.v >junk2.v
	vp_OverUnderAniso junk1.v junk2.v > ${RESDIR}/migalias.v

dotmig = gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=5.5 transp=1
${RESDIR}/%.v : %.H   # if cando %.H
	<$*.H Dots ${dotmig} > junk.H  out=${RESDIR}/$*.v

${RESDIR}/nmotraj.v:	nmotraj.x 
	nmotraj.x - > nmotraj.V 
	Cp nmotraj.V junk.V out=${RESDIR}/nmotraj.v

${RESDIR}/croshyp.v:	croshyp.x 
	croshyp.x - > croshyp.V 
	Cp croshyp.V junk.V out=${RESDIR}/croshyp.v

clean: jclean

include ${SEPINC}/SEP.bottom
