program FFT
  !%  Test case for two-dimensional Fourier Transformation
  use sep

  implicit none
  integer, parameter         :: nx=64, nt=64
  complex, dimension (nt,nx) :: cp

  call sep_init ()
  call to_history ("esize",8)
  call to_history ("n1",nt)
  call to_history ("n2",nx)
  call to_history ("label1","time")
  call to_history ("label2","space")
  call sep_close()

  cp = 0.
  cp(16,3)=1.;  cp(16,4)=4.;  cp(16,5)=6.;  cp(16,6)=4.;  cp(16,7)=1.
  cp(17,3)=1.;  cp(17,4)=4.;  cp(17,5)=6.;  cp(17,6)=4.;  cp(17,7)=1.
  call sep_write (cp)
  call exit(0)
end program FFT
