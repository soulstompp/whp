<?php
function f($s) { throw new RuntimeException("uncaught"); }
function g() { f("arg"); }
g();
