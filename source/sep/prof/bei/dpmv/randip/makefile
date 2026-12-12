include ${SEPINC}/SEP.top
LATOPTS = style=html
HTMLDIR = /sepwww/pub/sep/jon/trash/randip
UF77LIBS = ${VPLOTLIBF}   ${GEMLIB}
UF90LIBS = ${VPLOTLIBF}   ${GEMLIB}
UF77LIBS = ${VPLOTF}
UF90LIBS = ${VPLOTF90}

RESULTSER = randip
RESULTSNR = shelikof

default: view

publish: 
	/bin/rm -rf ${HTMLDIR}/*
	gmake burn clean ps html

${RESDIR}/randip.v:    cmp.x csp.x randip.p
	cmp.x par=randip.p > cmp.V ; Cp cmp.V junk.V out=cmp.v
	csp.x par=randip.p > csp.V ; Cp csp.V junk.V out=csp.v
	vp_SideBySideAniso csp.v cmp.v > ${RESDIR}/randip.v


${RESDIR}/randipquiz.v:    cmp.x csp.x randip.p
	cmp.x par=randip.p quiz=1> cmp.V ; Cp cmp.V junk.V out=cmp.v
	csp.x par=randip.p quiz=1> csp.V ; Cp csp.V junk.V out=csp.v
	vp_SideBySideAniso cmp.v csp.v > ${RESDIR}/randipquiz.v


clean: jclean

include ${SEPINC}/SEP.bottom
