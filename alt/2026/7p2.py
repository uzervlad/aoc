import z3

solver = z3.Solver()

locations = dict()

def get_location(id: str) -> tuple[z3.Int, z3.Int]:
	if id not in locations:
		locations[id] = (z3.FreshInt(), z3.FreshInt())

	return locations[id]

for line in open("7.txt").readlines():
	id, rest = line.split(" is ")

	rest = rest.split()
	print(id, rest)

	if rest[0] == "at":
		x, y = map(int, rest[1].split(','))
	elif rest[0] == "between":
		ax, ay = get_location(rest[1])
		bx, by = get_location(rest[3])
		x, y = (ax + bx) / 2, (ay + by) / 2
	else:
		dx, dy = map(int, rest[0].split(','))
		fx, fy = get_location(rest[2])
		x, y = fx + dx, fy + dy

	lx, ly = get_location(id)

	solver.add(lx == x)
	solver.add(ly == y)

print(solver.check())
model = solver.model()

x, y = locations["X"]

print(f"{model[x]},{model[y]}")