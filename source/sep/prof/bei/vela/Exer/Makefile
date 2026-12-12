### Makefile for GP210 Homework 3
###  due Monday 20 October
###
### TA James Rickett (james@sep)

include $(SEPINC)/SEP.top

SYSCALLS = avs read paper.ps print edit.paper
RESDIR = ./Fig
HTMLDIR = .
RESULTSER = pt1.combo.nmo pt1.combo.tr pt2.combo.tr pt2.combo.nmo \
 comparison.tr comparison.nmo pt3.combo.tr pt3.combo.nmo pt4.combo.tr \
 pt4.combo.nmo

scalept1 = min1=0 max1=3.5 min2=1 max2=4
scalept2 = min1=0 max1=3.5 min2=1 max2=4
scalept3 = min1=0 max1=2 min2=1 max2=4
scalept4 = min1=0 max1=2 min2=1 max2=4

labels = title=" " label1="time (s)" 
dn = >/dev/null
intplot = wantaxis=0 wantframe=0 dash=1 plotcol=5

graph = Graph $(labels) $(dn) yreverse=1 transp=y label2="velocity (km/s)"
grey = Grey $(labels) $(dn) label2="offset (km)"

$(RESDIR)/%.combo.tr.v: %.rms.avs.HH %.int.avs.HH Convert.x
	Convert.x <$*.rms.avs.HH >$*.rms.tr.H
	Convert.x <$*.int.avs.HH >$*.int.tr.H
	<$*.rms.tr.H $(graph) $(scale$*) out=$*.rms.tr.v
	<$*.int.tr.H $(graph) $(scale$*) out=$*.int.tr.v $(intplot)
	vp_Overlay $*.rms.tr.v $*.int.tr.v >$@

$(RESDIR)/comparison.%.v: $(RESDIR)/pt1.combo.%.v $(RESDIR)/pt2.combo.%.v
	vp_SideBySideAniso $(RESDIR)/pt1.combo.$*.v $(RESDIR)/pt2.combo.$*.v >$@

edit.paper: FORCE
	${EDITOR} paper.tex

$(RESDIR)/%.combo.nmo.v: %.nmo.HH
	<$*.nmo.HH $(grey) out=$@

avs: FORCE
	echo datapath=/scrsp1/james/class/${LOGNAME}_ >.datapath
	/usr/local/avs/bin/avs -netdir /usr/local/src/our/avs/networks/labs \
	-data ${HOME}/hw3 -nohw 

clean: jclean

include $(SEPINC)/SEP.bottom
