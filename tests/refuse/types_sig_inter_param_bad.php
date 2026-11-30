<?php
interface I {} interface J {} class A { function m(I $x) {} }
class B extends A { function m(I&J $x) {} }
echo "ran\n";
