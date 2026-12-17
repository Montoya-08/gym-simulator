with open(r'C:\Users\telefonica\Desktop\Gym Simulator\src\game\workout_ui.rs', 'r', encoding='utf-8') as f:
    lines = f.readlines()

for i, line in enumerate(lines):
    if 'HUD de entrenamiento activo' in line:
        print(f'HUD section at line {i+1}')
        break
