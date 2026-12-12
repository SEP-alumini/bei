#
# 	2-D Hardwired model.
#
#	Model.x  par=  > out.H
#
#%

integer n1, n2
from par:	integer n1, n2
allocate:	real  model(n1,n2)

subroutine submain( model, n1,n2 )
integer i1,i2,n1,n2,n3 
real model(n1,n2), o1,d1, o2,d2, o3,d3, taper

from par:	real	o1=0,d1, o2=0,d2, o3=0,d3=1
n3=1

to history:	integer	n1,n2,n3
to history:	real	o1=0,d1, o2,d2, o3,d3

call hclose()


# Zero array...
do i2=1,n2 { do i1=1,n1 { model(i1,i2)= 0. } }

# Point diffractors...
model(n1/4,n2/2)= 10.
model(3*n1/4,n2/2)= 10.
model(n1/2,n2/3)= 10.
model(n1/2,2*n2/3)= 10.


# Flat layers...
do i2=1,n2{ 
	model(n1/3,i2)= +1.
	model(2*n1/3,i2)= +1.
}

# steep dip fault...
do i2=1,n2 {  do i1=1,n1 {  if(i1.eq.1*i2)  model(i1,i2)= 1. } }


# Taper edges...
do i2=1,n2/20 {  
	taper= float(i2)/float(n2/20)
	do i1=1,n1 { model(i1,i2)= taper*model(i1,i2) }
} 
do i2=n2-n2/20,n2 {  
	taper= float(n2-i2)/float(n2/20)
	do i1=1,n1 { model(i1,i2)= taper*model(i1,i2) }
} 
# Taper top...
do i2=1,n2 { do i1=1,n1/10 { 
	taper= float(i1)/float(n1/10)
	model(i1,i2)= taper*model(i1,i2) }
} 


call srite( 'out',  model, n1*n2*4)

return; end

