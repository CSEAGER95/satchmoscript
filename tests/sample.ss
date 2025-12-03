var x = 10;
var y = 3;
print "x + y =";
print x + y;

if (x > y and true) {
  print "x > y";
} else {
  print "x <= y";
}

for (var i = 0; i < 3; i = i + 1) {
  print i;
}

var sum = 0;
var j = 0;
while (j < 5) {
  sum = sum + j;
  j = j + 1;
}
print "sum(0..4) =";
print sum;

var maybe = nil;
var fallback = maybe or "default";
print fallback;

print true;
print false;
print nil;