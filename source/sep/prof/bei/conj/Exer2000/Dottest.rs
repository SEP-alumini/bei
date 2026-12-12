# dot product test
#% 

integer n1
from par  	:       integer n1=128
allocate	:	real xtilda(n1),ytilda(n1),x(n1),y(n1)

subroutine Dottest(n1,xtilda,ytilda,x,y)
#
integer n1,i1, iseed
real xscalar, yscalar
real xtilda(n1),ytilda(n1),x(n1),y(n1)
real rand01
#
call zero(n1, x)
call zero(n1, y)
call zero(n1, xtilda)
call zero(n1, ytilda)
#
# fill x and y with random numbers:
iseed=1993
do i1=1,n1{
	x(i1) = rand01( iseed)
	y(i1) = rand01( iseed)
	}


#################################################################
##  Fill in the next two lines to compute the vectors xtilda and 
##  ytilda 
#################################################################

#
#


# calculate the inner product:
xscalar=0.
yscalar=0.
do i1=1,n1 {
	xscalar=xscalar+xtilda(i1)*x(i1)
	yscalar=yscalar+ytilda(i1)*y(i1)
	}
write(0,*) 'xscalar=',xscalar,'        yscalar=',yscalar
return;end
