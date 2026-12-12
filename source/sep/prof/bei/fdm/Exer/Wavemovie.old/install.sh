#!/bin/csh -fx
cd /homes/sep/prof/284
set users = `cat /home/oas/sep/prof/284/classlist`
foreach u ($users)
echo $u
cd $u
mkdir Comp8
chown $u Comp8
chmod 700 Comp8
cp /homes/sep/prof/iei/omx/Exer/Wavemovie/cakefile Comp8/.
cp /homes/sep/prof/iei/omx/Exer/Wavemovie/assignment.tex Comp8/.
cp /homes/sep/prof/iei/omx/Exer/Wavemovie/*.rt Comp8/.
cp /homes/sep/prof/iei/omx/Exer/Wavemovie/*.rs Comp8/.
chown $u Comp8/*
chmod 600 Comp8/*
cd ..
end
