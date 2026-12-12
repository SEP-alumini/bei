include ${SEPINC}/SEP.top
include ${SEPINC}/GEM90

#UF90LIBS = -lnmo -lcompops -llinops -lseplib 
#UF90LIBS = -lbeiops -lgemops -lsep2df90 
UF90LIBS = ${BEILIB90} -lgeef90 -lsep2df90

RESULTSER = cvstacks90 velscan90 cvdmostks90 wgdmostk90 wgdmomig90

midpts = ../../Data/midpts.HH
coffs =  ../../Data/coffs.HH
inter =  ../../Inter

plot = Byte | Ta2vplot > /dev/null

default : view

${RESDIR}/cvstacks90.v ${RESDIR}/cvstacks90.v3: ${midpts} Veltran.x
	< ${midpts} Window min1=.8 max1=2.4  > subset.H
	< subset.H  Veltran.x vmin=1.7 vmax=1.7 ns=1 |Window> slow.H
	< subset.H  Veltran.x vmin=2.2 vmax=2.2 ns=1 |Window> fast.H
	< slow.H ${plot} title="Stack at slower velocity" out=slow.v
	< fast.H ${plot} title="Stack at faster velocity" out=fast.v
	vp_OverUnderAniso fast.v slow.v > ${RESDIR}/cvstacks90.v
	vp_Movie fast.v slow.v          > ${RESDIR}/cvstacks90.v3

${RESDIR}/velscan90.v : ${midpts} dmo.H Veltran.x
#jim's	< ${midpts} Window f3=114 n3=4 | Veltran.x vmin=1.7 vmax=2.3 > junk1.H
	< ${midpts} Window f3=174 n3=1 | Veltran.x vmin=1.7 vmax=2.8 > junk1.H
	< dmo.H  Window f3=174 n3=1 | Veltran.x vmin=1.7 vmax=2.8 > junk2.H
	< junk1.H ${plot} out=before.v title="Slowness scan"
	< junk2.H ${plot} out=after.v  title="Slowness after DMO"
	vp_SideBySideAniso before.v after.v > ${RESDIR}/velscan90.v

dmo.H: ${midpts} Coffnmo.x Dmo.x
#	< ${midpts} Transp plane=23          > coffs.H   Hey, crashes!
	<${coffs}   Coffnmo.x adj=1 mute=1   > nmo.H
	< nmo.H  Dmo.x velocity=2.0       > ndmo.H
	<ndmo.H  Coffnmo.x adj=0 mute=0   > dmoy.H
	<dmoy.H	Transp plane=23           >  dmo.H

${RESDIR}/cvdmostks90.v : dmo.H Veltran.x  
	< dmo.H Window min1=.8 max1=2.4 > subset.H
	< subset.H  Veltran.x vmin=1.7 vmax=1.7 ns=1 |Window> slow.H
	< subset.H  Veltran.x vmin=2.2 vmax=2.2 ns=1 |Window> fast.H
	< slow.H ${plot} title="DMO stack at slower velocity" out=slow.v
	< fast.H ${plot} title="DMO stack at faster velocity" out=fast.v
	vp_OverUnderAniso fast.v slow.v > ${RESDIR}/cvdmostks90.v

${RESDIR}/wgdmostk90.v ${RESDIR}/wgdmomig90.v:dmo.H Stack1.x Kirchhoff.x ${inter}/bestslow.H 
	<dmo.H Stack1.x slowfit=${inter}/bestslow.H mute=1|Window>stack.H
	<stack.H Kirchhoff.x slowfit=${inter}/bestslow.H > dsmig.H
	<stack.H ${plot} out=${RESDIR}/wgdmostk90.v title="DMO Stack"
	<dsmig.H ${plot} out=${RESDIR}/wgdmomig90.v title="Migrated DMO Stack"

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
