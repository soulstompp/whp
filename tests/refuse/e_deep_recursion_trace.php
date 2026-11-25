<?php
function r($n) { if ($n === 0) throw new Exception("bottom of 25"); r($n - 1); }
r(25);
