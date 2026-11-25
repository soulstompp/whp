<?php
class A { function __toString(): string { throw new Exception("from __toString"); } } // refused here
echo "x", new A, "\n";
