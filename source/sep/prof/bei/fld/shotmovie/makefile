include ${SEPINC}/SEP.top
UF77LIBS = ${BEILIB}
UTUBEFLAGS = -geometry 220x420
RESULTSER = shotmovie

plot = Wiggle pclip=100 zplot=1. title= " " transp=1 yreverse=1>/dev/null
ta2vplot = Ta2vplot title=" " > /dev/null
rasplot = Byte > junk97.H; <junk97.H ${ta2vplot}

default: view

${RESDIR}/shotmovie.v : ../../Data/shots.HH   ${RESDIR}/shotmovie.v3 
	< ../../Data/shots.HH Window n3=1 n1=600 > cdp.H
	<   cdp.H ${rasplot} out=${RESDIR}/shotmovie.v

${RESDIR}/shotmovie.v3 :   ../../Data/shots.HH  
	< ../../Data/shots.HH Window f1=250 n1=150 n2=32 n3=45 > junk.H
	<   junk.H ${rasplot}   out=${RESDIR}/shotmovie.v3

clean: jclean

include ${SEPINC}/SEP.bottom
