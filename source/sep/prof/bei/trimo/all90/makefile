include ${SEPINC}/SEP.top

HARDCOPY =

UF90LIBS = ${BEILIB90}

nmolist = boxmo0 boxmo1 trimo0 trimo1
miglist = migalias aamod aad0 aad1 aad1h aamig2 aamig0
vellist = aacdp  aavel0  aavel1 velsmear adataavel
tralist = nmotraj croshyp

#RESULTSER = oversamp ${nmolist} ${miglist} ${vellist} ${tralist}
RESULTSER = oversamp90 boxmo090 boxmo190 trimo090 trimo190 migalias90 aamod90 aad090 aad190 aad1h90 aamig290 aamig090 aacdp90 aavel090 aavel190 velsmear90 adataavel90 

plot =	Wiggle pclip=100 zplot=2.
dotvel = gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=6. transp=1 title=" " label1=" "
dotsamp = gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=1.2 transp=1 title=" " label1=" " connect=3


default: view

#FRAME = xll=1.8 yll=.1 xur=12.5 yur=10.1
frame = crowd2=.96 crowd1=.80
${RESDIR}/oversamp90.v : oversamp.p Oversamp.x Localav.x 
	Spike  par=oversamp.p  n2=1 > model.H
	< model.H Oversamp.x j2=50 n2=500> dense.H
	< dense.H Localav.x  j2=50 > spars.H
	< dense.H Byte pclip=100  > dense.A
	< dense.A Ta2vplot  ${frame} > dense.V out=dense.v
#	< dense.H Dots ${dotsamp}    > dense.V out=dense.v
	< spars.H Dots ${dotsamp}    > spars.V out=spars.v  overlap=5.0
	vp_SideBySideAniso dense.v spars.v  > ${RESDIR}/oversamp90.v


${RESDIR}/aacdp90.v:  Velmod3.x Veltran.x
	Velmod3.x nt=75 nx=20 nx=30 ns=35 xmin=.2 > mod.H
	<mod.H   Veltran.x adj=0 antialias=1 psun=1> dat.H
	<dat.H   Dots ${dotvel} > junk1.H out=${RESDIR}/aacdp90.v

${RESDIR}/aavel%90.v :  Velmod.x Veltran.x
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
	vp_OverUnderAniso top.v bot.v         > ${RESDIR}/aavel$*90.v

${RESDIR}/adataavel90.v :  Velmod.x Veltran.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1. > mod.H
	<mod.H   Veltran.x adj=0 psun=1 antialias=0 > dat.H
	<dat.H   Veltran.x adj=1 psun=1 antialias=1 > mod2.H
	<mod2.H  Veltran.x adj=0 psun=1 antialias=1 > dat2.H
	<mod.H   Dots ${dotvel} > junk1.H out=mod.v
	<dat.H   Dots ${dotvel} > junk1.H out=dat.v
	<mod2.H  Dots ${dotvel} > junk1.H out=${RESDIR}/adataavel90.v

${RESDIR}/velsmear90.v :  Velmod.x Veltran.x
	Velmod.x nt=75 nx=20 nx=40 ns=35 xmin=-1.   > mod.H
	<mod.H   Veltran.x adj=0 psun=0 antialias=1 > dat.H
	<dat.H   Veltran.x adj=1 psun=0 antialias=1 > mod2.H
	<mod.H   Dots ${dotvel} > junk1.H out=mod.v
	<dat.H   Dots ${dotvel} > junk1.H out=dat.v
	<mod2.H  Dots ${dotvel} > junk1.H out=mod2.v
	vp_SideBySideAniso mod2.v dat.v  > ${RESDIR}/velsmear90.v

${RESDIR}/veliter90.v : Velmod.x Veliter.x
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
${RESDIR}/%90.v : box.p Stack.x %.p #if exist %.p and not cando %.H
	Spike  par=box.p  n2=1                                       > model.H
	< model.H Stack.x adj=0 par=box.p par=$*.p $*=1| Scale axis=12 > gather.H
	<gather.H Stack.x adj=1           par=$*.p $*=1| Scale axis=1  > stack.H
	< model.H Scale                                              > zero.H
	Merge axis=2 space=n model.H zero.H gather.H zero.H stack.H  > merge.H
	<merge.H Dots par=box.p ${dotgath} par=$*.p > junk.H out=${RESDIR}/$*90.v

aamod.H aad0.H aad1.H aad1h.H : Image.x Kirchhoff.x aamod.p Halfdif.x
	         Image.x par=aamod.p  > aamod.H
#		Sergey uses pul=0, but it didn't work
#	<aamod.H   Kirchhoff.x aal=2 v0=3. pul=0 adj=0 anti=0       > aad0.H
#	<aamod.H   Kirchhoff.x aal=2 v0=3. pul=0 adj=0 anti=1       > aad1.H
	<aamod.H   Kirchhoff.x aal=2 v0=3. pul=1 adj=0 anti=0       > aad0.H
	<aamod.H   Kirchhoff.x aal=2 v0=3. pul=1 adj=0 anti=1       > aad1.H
	<aad1.H    Halfdif.x adj=0                 > aad1h.H

aamig2.H aamig0.H : aad1h.H Halfdif.x
	<aad1h.H Halfdif.x adj=1 | Kirchhoff.x aal=2 v0=3. pul=0 adj=1 anti=2 > aamig2.H
	<aad1h.H Halfdif.x adj=1 | Kirchhoff.x aal=2 v0=3. pul=0 adj=1 anti=0 > aamig0.H

${RESDIR}/migalias90.v: ${RESDIR}/aamod90.v ${RESDIR}/aad1h90.v ${RESDIR}/aamig290.v ${RESDIR}/aamig090.v
	vp_SideBySideAniso ${RESDIR}/aamod90.v ${RESDIR}/aad1h90.v    >junk1.v
	vp_SideBySideAniso ${RESDIR}/aamig290.v ${RESDIR}/aamig090.v >junk2.v
	vp_OverUnderAniso junk1.v junk2.v > ${RESDIR}/migalias90.v

dotmig = gaineach=0 dots=0 seemean=1 strings=1 constsep=1 overlap=5.5 transp=1
${RESDIR}/%90.v : %.H   # if cando %.H
	<$*.H Dots ${dotmig} > junk.H  out=${RESDIR}/$*90.v

clean: jclean

include ${SEPINC}/SEP.bottom

