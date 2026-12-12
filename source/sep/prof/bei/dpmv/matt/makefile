include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
SEMINAR =
ta2vplot =  Ta2vplot title=" "> /dev/null

#FIGLIST = Cos.0 Cos.010 Cos.01 Cos.1 Cos.10 Cos.101
#FIGLIST = Dmo.0 Dmo.010 Dmo.01 Dmo.1 Dmo.10 Dmo.101
RESULTSER = Cos.0 Cos.1 frocca sergey coffs dmatt

default : view

${RESDIR}/sergey.v : Cos.x Checker.x
	Spike par=spike.p nsp=1 k1=150 k2=100      > junk0.H
	<     junk0.H Cos.x velocity=2.0 adj=1 h=0 >  junk.H
	<      junk.H Checker.x                    > junk1.H
	<     junk1.H Cos.x velocity=2.0 adj=0     > junk2.H
	<     junk2.H Window n1=120 f1=120 | Tpow tpow=-2 > junk3.H
	<junk3.H Byte pclip=99 | ${ta2vplot} title="Inverse(DMO+NMO)" out=${RESDIR}/sergey.v 

${RESDIR}/frocca.v : Cos.x Checker.x  
	Spike par=spike.p nsp=1 k1=150 k2=100       > junk0.H
	<     junk0.H Cos.x velocity=2.0 adj=1     > junk.H
	<      junk.H Checker.x                     > junk1.H
	<     junk1.H Cos.x velocity=2.0 adj=0 h=0 > junk2.H
	<     junk2.H Window n1=120 | Tpow tpow=0  > junk3.H
	<junk3.H Byte pclip=99 | ${ta2vplot} title=Rocca out=${RESDIR}/frocca.v 

spike.H:         spike.p 
	Spike par=spike.p | Smooth rect1=3 rect2=3 >spike.H

${RESDIR}/spike.v: spike.H
	<       spike.H Byte pclip=100| ${ta2vplot}           out=${RESDIR}/spike.v 

${RESDIR}/coffs.v: spike.H Dmo.x
	<       spike.H Dmo.x velocity=2.0 adj=0 > junk.H
	<junk.H Byte pclip=100| ${ta2vplot} title=Cheops_after_NMO out=${RESDIR}/coffs.v 

${RESDIR}/dmatt.v: spike.H Dmo.x
	<       spike.H Dmo.x velocity=2.0 adj=1 > junk.H
	<junk.H Byte pclip=100| ${ta2vplot} title=Roccas_smiles out=${RESDIR}/dmatt.v 

${RESDIR}/%.0.v:   spike.H %.x
	<       spike.H $*.x velocity=2.0 adj=0 > junk.H
	<junk.H Byte pclip=100| ${ta2vplot} title=Constant_offset out=${RESDIR}/$*.0.v 

${RESDIR}/%.1.v:   spike.H %.x
	<       spike.H $*.x velocity=2.0 adj=1 > junk.H
	<junk.H Byte pclip=100| ${ta2vplot} title=Constant_offset out=${RESDIR}/$*.1.v 

${RESDIR}/%.01.v:  spike.H %.x
	<       spike.H $*.x velocity=2.0 adj=0 > junk.H
	<        junk.H $*.x velocity=2.0 adj=1 > junk2.H
	<junk2.H Byte pclip=100| ${ta2vplot}               out=${RESDIR}/$*.01.v 

${RESDIR}/%.10.v:  spike.H %.x
	<       spike.H $*.x velocity=2.0 adj=1 > junk.H
	<        junk.H $*.x velocity=2.0 adj=0 > junk2.H
	<junk2.H Byte pclip=100| ${ta2vplot}               out=${RESDIR}/$*.10.v 

${RESDIR}/%.010.v: spike.H %.x
	<       spike.H $*.x velocity=2.0 adj=0 > junk.H
	<        junk.H $*.x velocity=2.0 adj=1 > junk2.H
	<       junk2.H $*.x velocity=2.0 adj=0 > junk3.H
	<junk3.H Byte pclip=100 | ${ta2vplot}               out=${RESDIR}/$*.010.v 

${RESDIR}/%.101.v: spike.H %.x
	<       spike.H $*.x velocity=2.0 adj=1 > junk.H
	<        junk.H $*.x velocity=2.0 adj=0 > junk2.H
	<       junk2.H $*.x velocity=2.0 adj=1 > junk3.H
	<junk3.H Byte pclip=100 | ${ta2vplot}               out=${RESDIR}/$*.101.v 

#Dmo.x : dmokirch.o

#Cos.x : cosmig.o

clean: jclean

include ${SEPINC}/SEP.bottom
