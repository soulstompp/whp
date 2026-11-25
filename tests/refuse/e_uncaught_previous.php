<?php
function inner() { throw new InvalidArgumentException("root cause", 1); }
try { inner(); } catch (Exception $e) { throw new RuntimeException("wrapped", 2, $e); } // refused here
