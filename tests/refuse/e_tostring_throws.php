<?php
class A { function __toString(): string { throw new Exception("from __toString"); } }
echo "x", new A, "\n";
