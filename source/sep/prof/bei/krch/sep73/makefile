include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = kfgood skmig kirspec skmod
default : view

${RESDIR}/kfgood.v ${RESDIR}/kfgood.v3  : mod3.v dki3.v 
	vp_SideBySideAniso  mod3.v dki3.v > ${RESDIR}/kfgood.v
	vp_Movie            mod3.v dki3.v > ${RESDIR}/kfgood.v3

${RESDIR}/skmig.v ${RESDIR}/skmig.v3 foo: 			mod3.v	kir.v
	vp_SideBySideAniso	mod3.v	kir.v	> ${RESDIR}/skmig.v
	vp_Movie	        mod3.v	kir.v	> ${RESDIR}/skmig.v3

dotspec = Dots yreverse=1 labels="m=model:f * recon:recon" label1=Hz dots=0
${RESDIR}/kirspec.v:	mod3.H kir.H
	<mod3.H Spectrum mode=all    | Scale axis=123  > junk.mod
	<kir.H Spectrum  mode=all    | Scale axis=123  > junk.mig
	<junk.mig Tpow tpow=1| Scale axis=123  > junk.tpow
	Merge axis=2 space=n junk.mod junk.tpow junk.mig > junk.merge
	<junk.merge  ${dotspec} > kirspec.V out=${RESDIR}/kirspec.v

${RESDIR}/skmod.v : 		skmod1.v skmod2.v 
	vp_OverUnderAniso 	skmod1.v skmod2.v > ${RESDIR}/skmod.v

skmod%.v : mod%.v dki%.v
	vp_SideBySideAniso	mod$*.v	dki$*.v	> skmod$*.v

mod%.H : Sigmoid.x     kirsig.p     %.p
	 Sigmoid.x par=kirsig.p par=$*.p > junk.H
	<junk.H Smooth par=kirsig.p diff1=1 | Smooth par=kirsig.p >mod$*.H

dki%.H:  mod%.H Kirchhoff.x
	<mod$*.H Kirchhoff.x adj=0   > dki$*.H

kir.H:	 dki3.H Kirchhoff.x
	<dki3.H Kirchhoff.x adj=1   > kir.H

dots = Dots constsep=1 dots=0 strings=0 transp=1 overlap=1.9 gaineach=0

%.A %.V %.v : %.H  #if cando %.H
	<$*.H Byte > $*.A
	<$*.A Ta2vplot title=$* labelsz=12 > $*.V out=$*.v

clean: jclean

include ${SEPINC}/SEP.bottom
