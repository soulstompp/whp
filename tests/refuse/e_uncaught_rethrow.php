<?php
try { throw new Exception("first"); } catch (Exception $e) { echo "caught, rethrowing\n"; throw $e; } // refused here
