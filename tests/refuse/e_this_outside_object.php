<?php
class A { static function s() { return $this->x; } } // refused here
echo A::s();
