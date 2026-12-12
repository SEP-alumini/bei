program DPtest
  use causint
  use aanmo
  use nnnmo
  use mo_mod
  use dottest

  implicit none
  integer, parameter                :: nt=100, nk=2
  real,    parameter                :: t0=0., z0=0., dz=0.01, x0=0., dx=0.1
  real,    dimension (1), parameter :: x = 0.1
  real,    dimension (2)            :: dot1, dot2

  call nnnmo_init (t0, z0, dz, nt)
  call nnnmo_step (.true., nk-1, lin_int, hyper_time, cos2D_ampl, x)
  call dot_test (nnnmo_lop, nt, nt, dot1, dot2)
  call nnnmo_close ()

  write (6,*) dot1
  write (6,*) dot2

  call aanmo_init (t0, z0, dz, nt, nk)
  call aanmo_step (.true., hyper_time, cos2D_ampl, x, hyper_slope, 1., dx)
  call dot_test (aanmo_lop, nt, nt, dot1, dot2)
  call aanmo_close ()

  write (6,*) dot1
  write (6,*) dot2

  call dot_test (causint_lop, nt, nt, dot1, dot2)

  write (6,*) dot1
  write (6,*) dot2

end program DPtest
