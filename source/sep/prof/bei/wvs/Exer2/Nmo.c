/*  Apply Normal MoveOut to a gather  */

/*  Nmo  vel=vel.H  <  data.H  >  modl.H  */


main( argc, argv )
/*%%%%%%%%%%%%%%*/
char *argv[] ;
int   argc   ;
{
float *data, *vel     ;
float *modl           ;
float  d1, o1, d2, o2 ;
float  d12, o12       ;
int    esize          ;
int    n1, n2, N2     ;
int    n12, ntrp      ;


ntrp = 8 ;

initpar( argc, argv ) ;

hetch( "n1"   , "d", &n1    ) ;
hetch( "d1"   , "f", &d1    ) ;
hetch( "o1"   , "f", &o1    ) ;
hetch( "n2"   , "d", &n2    ) ;
hetch( "d2"   , "f", &d2    ) ;
hetch( "o2"   , "f", &o2    ) ;
hetch( "esize", "d", &esize ) ;

auxin( "vel" )                   ;
auxpar( "n1", "d", &n12, "vel" ) ;
auxpar( "d1", "f", &d12, "vel" ) ;
auxpar( "o1", "f", &o12, "vel" ) ;

N2 = n2 + 4 ;

data = (float*) malloc( n1 * n2 * sizeof( float ) ) ;
modl = (float*) malloc( n1 * N2 * sizeof( float ) ) ;
vel  = (float*) malloc( n12     * sizeof( float ) ) ;

putch( "n1"   , "d", &n1    ) ;
putch( "d1"   , "f", &d1    ) ;
putch( "o1"   , "f", &o1    ) ;
putch( "n2"   , "d", &N2    ) ;
putch( "d2"   , "f", &d2    ) ;
putch( "o2"   , "f", &o2    ) ;
putch( "esize", "d", &esize ) ;

hclose() ;

sreed( "vel", vel , n12     * esize ) ;
sreed( "in" , data, n1 * n2 * esize ) ;
printf("Hi");

nmo( n1, n12, n2, ntrp, data, modl, vel, o1, d1, o2, d2, o12, d12 ) ;

srite( "out", modl, n1 * N2 * esize ) ;
}
