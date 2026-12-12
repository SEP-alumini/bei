include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
#COLOR   = n
#FAT     = 1
#FATMULT = 1.5
#INVRAS  = n

RESULTSER = cube

default: view
cubeplot = Cubeplot crowd=.72 popup=n popup_file=cube.panel flat=y
myface = movie=0 frame1=320 frame2=3 frame3=20 point1=.75 title=" "
null = /dev/null

${RESDIR}/cube.v :  ${RESDIR}/cube.A makefile
	${cubeplot} < ${RESDIR}/cube.A ${myface} flat=y >${null} out=flat.v
	${cubeplot} < ${RESDIR}/cube.A ${myface} flat=n >${null} out=cube.v
	vp_OverUnderAniso flat.v cube.v > ${RESDIR}/cube.v

cube.action: ${RESDIR}/cube.A cube.panel
	<     ${RESDIR}/cube.A ${cubeplot} popup=y | Tube cachepipe=n

${RESDIR}/cube.A : ../../Data/shots.HH
	< ../../Data/shots.HH Window n1=400 n2=24       > cube.H
	echo title=thanks_to_Steve >> cube.H
	<cube.H Byte > ${RESDIR}/cube.A out=stdout

clean: jclean

include ${SEPINC}/SEP.bottom
