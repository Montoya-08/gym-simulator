with open(r'C:\Users\telefonica\Desktop\Gym Simulator\src\game\workout_ui.rs', 'r', encoding='utf-8') as f:
    content = f.read()

# Simple brace balance check
depth = 0
line_num = 0
for line in content.split('\n'):
    line_num += 1
    depth += line.count('(') + line.count('{') - line.count(')') - line.count('}')
    if depth < 0:
        print(f'Negative depth {depth} at line {line_num}: {repr(line[:80])}')
        depth = 0
print(f'Final depth: {depth}')

# Check lines around 210-225
lines = content.split('\n')
for i in range(210, min(225, len(lines))):
    bal = lines[i].count('(') - lines[i].count(')') + lines[i].count('{') - lines[i].count('}')
    print(f'{i+1}: bal={bal} : {repr(lines[i][:100])}')
