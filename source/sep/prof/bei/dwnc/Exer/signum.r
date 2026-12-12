real function signum(x)
real x
if (x.eq.0) {signum = 0.} 
else {signum = x/abs(x)}
return;end