include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
RESULTSER = cvstacks velscan cvdmostks wgdmostk wgdmomig
RESULTSER = cvstacks velscan           wgdmostk wgdmomig

R = $(RESDIR)

midpts = ../../Data/midpts.HH
coffs =  ../../Data/coffs.HH
inter =  ../../Inter

plot = Byte | Ta2vplot > /dev/null

default : view

${RESDIR}/cvstacks.v ${RESDIR}/cvstacks.v3: ${midpts} Veltran.x
	< ${midpts} Window min1=.8 max1=2.4  > subset.H
	< subset.H  Veltran.x vmin=1.7 vmax=1.7 ns=1 |Window> slow.H
	< subset.H  Veltran.x vmin=2.2 vmax=2.2 ns=1 |Window> fast.H
	< slow.H ${plot} title="Stack at slower velocity" out=slow.v
	< fast.H ${plot} title="Stack at faster velocity" out=fast.v
	vp_OverUnderAniso fast.v slow.v > ${RESDIR}/cvstacks.v
	vp_Movie fast.v slow.v          > ${RESDIR}/cvstacks.v3

${RESDIR}/velscan.v ${RESDIR}/velscan.v3 : ${midpts} dmo.H Veltran.x
#jim's	< ${midpts} Window f3=114 n3=4 | Veltran.x vmin=1.7 vmax=2.3 > junk1.H
	< ${midpts} Window f3=174 n3=1 | Veltran.x vmin=1.7 vmax=2.8 > junk1.H
	< dmo.H  Window f3=174 n3=1 | Veltran.x vmin=1.7 vmax=2.8 > junk2.H
	< junk1.H ${plot} out=before.v title="Slowness scan"
	< junk2.H ${plot} out=after.v  title="Slowness after DMO"
	vp_SideBySideAniso before.v after.v > ${RESDIR}/velscan.v
	vp_Movie           before.v after.v > ${RESDIR}/velscan.v3


dmo.H: ${midpts} Coffnmo.x Dmo.x
#	< ${midpts} Transp plane=23          > coffs.H   Hey, crashes!
	<${coffs}   Coffnmo.x adj=1 mute=1   > nmo.H
	< nmo.H  Dmo.x velocity=2.0       > ndmo.H
	<ndmo.H  Coffnmo.x adj=0 mute=0   > dmoy.H
	<dmoy.H	Transp plane=23           >  dmo.H

${RESDIR}/cvdmostks.v ${RESDIR}/cvdmostks.v3: dmo.H Veltran.x  
	< dmo.H Window min1=.8 max1=2.4 > subset.H
	< subset.H  Veltran.x vmin=1.7 vmax=1.7 ns=1 |Window> slow.H
	< subset.H  Veltran.x vmin=1.9 vmax=1.9 ns=1 |Window> medi.H
	< subset.H  Veltran.x vmin=2.2 vmax=2.2 ns=1 |Window> fast.H
	< slow.H ${plot} title="DMO stack at slower velocity" out=slow.v
	< medi.H ${plot} title="DMO stack at medium velocity" out=medi.v
	< fast.H ${plot} title="DMO stack at faster velocity" out=fast.v
	vp_OverUnderAniso fast.v slow.v > ${RESDIR}/cvdmostks.v
	vp_Movie   fast.v medi.v slow.v > ${RESDIR}/cvdmostks.v3

#${RESDIR}/wgdmostk.v ${RESDIR}/wgdmomig.v:dmo.H Stack1.x Kirchhoff.x ${inter}/bestslow.H 
#	<dmo.H Stack1.x slowfit=${inter}/bestslow.H mute=1|Window>stack.H
#	<stack.H Kirchhoff.x slowfit=${inter}/bestslow.H > dsmig.H
#	<stack.H ${plot} out=${RESDIR}/wgdmostk.v title="DMO Stack"
#	<dsmig.H ${plot} out=${RESDIR}/wgdmomig.v title="Migrated DMO Stack"

$R/wgdmostk.v $R/wgdmostk.v3 $R/wgdmomig.v $R/wgdmomig.v3 foo : dmo.H Stack1.x Kirchhoff.x ${inter}/bestslow.H $R/../vela/agcstack.v
	<dmo.H Stack1.x slowfit=${inter}/bestslow.H mute=1|Window>stack1.H
	<stack1.H Kirchhoff.x slowfit=${inter}/bestslow.H > dsmig.H
	<stack1.H ${plot} out=$R/wgdmostk.v title="DMO Stack"
	<dsmig.H  ${plot} out=$R/wgdmomig.v title="Migrated DMO Stack"
	vp_Movie         $R/wgdmostk.v $R/wgdmomig.v > $R/wgdmomig.v3
	vp_Movie $R/../vela/agcstack.v $R/wgdmostk.v > $R/wgdmostk.v3

#  Black stuff stripped below
#	< CLASSDATA/midpts.HH Transp plane=23              >CLASSDATA/coffs.HH
#	< CLASSDATA/coffs.HH Coffnmo.x velocity=2.0 adj=1 >WGnmo.H
#	< WGnmo.H          Kdmo.x    velocity=2.0 adj=1   >wgdmo.HH
#	< wgdmo.HH Coffnmo.x velocity=2.0 adj=0 	   >WGnmi.H
#	< WGnmi.H Transp plane=23	     		   >wgdmocmp.H
#	< dmocube.H  Mutter | Stack1 slowfit=CLASSDATA/bestslow.H > wgdmostk.H
#       < dmocube.H  Mutter | Veltran.x par=veltran.p > cvdmo.HH

# Ideas:
#	Make a Movie directory? for comparing miscellaneous chapters.
#	Add some good results to the ${inter} directory.
#	new figures,
#		COS Prestack migration.
#			Migrated  Stack Invnmo_v0   DMO nmo_v0
#			Migrated  Stack Invnmo_v(z) DMO nmo_v(z)
#	

clean: jclean

include ${SEPINC}/SEP.bottom
