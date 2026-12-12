### Makefile for GP210 Homework 2
###  due Wednesday 18 October
###
### TA Marie Prucha (marie@sep)

# include SEP rules
include $(SEPINC)/SEP.top

# subroutine libraries to link f77 (ratfor) with
UF77LIBS = ${BEILIBF} 

# define nearby directories
RESDIR = ./Fig

# define figures
RESULTSER = causint

labels = labels="in1:C in1:CC in1:in2:C in2:CC in2:CCC in2"
dotargs = yreverse=1 overlap=.8 constsep=1 Xdots=0 connect=0

${RESDIR}/causint.v : Causint.x
	Causint.x hello | Dots $(labels) $(dotargs) > junk2.H out=$@

dottest.view: FORCE Dottest.x
	Dottest.x n1=128




Causint.x : causint1.o
Dottest.x : causint1.o

#  For cleaning up
clean: jclean

include $(SEPINC)/SEP.bottom
