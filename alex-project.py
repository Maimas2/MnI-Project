# All values are in MKS! Eg. densities are kg/m^3, times are all in seconds etc etc

# If false, then all vpython lines are never called
DoingVisuals=True

from enum import Enum
import math
from vpython import *
import copy

ObjectType = Enum('ObjectType', [('RIGID_BODY', 0), ('GAS_GIANT', 1), ('SUN', 2)])

# Unit conversions, moreso for more readable code and units
KM = 1000
AU = 150000000 * KM
G = 6.67e-11
MINUTE = 60

class SolarObject:
    type = None
    position = vec(0, 0, 0)
    momentum = vec(0, 0, 0)
    radius = 0
    density = 0
    net_force = vec(0, 0, 0)
    color = None
    
    def __init__(self, new_type, new_pos, new_vel, new_rad, new_density, new_color):
        self.type = new_type
        self.position = new_pos
        self.momentum = new_vel * new_density * 4/3 * pi * new_rad**3
        self.radius = new_rad
        self.density = new_density
        self.color = new_color
    
    def create_visual(self):
        if DoingVisuals:
            self.vpython_display = sphere(
                pos=self.position,
                radius=max(self.radius*8, 1e9),
                color=self.color,
                make_trail=True,
                # trail_type='points',
                retain=50
            )

    def mass(self):
        "Returns the mass of this object, derived from radius and density"
        return self.density * 4/3 * pi * self.radius**3
        
    
    def gravity_on(self, other_object):
        "Returns the force of gravity, vector, that `self` applies on `other_object`"
        return -G * self.mass() * other_object.mass() / mag2(self.position - other_object.position) * norm(self.position - other_object.position)
    
    def should_merge_with(self, other_object):
        "Return boolean as to whether this object is close enough to other_object such that tidal forces would tear one apart. Calculation is per the Roche Limit."
        # All calculations are done under the assumption that object is the more massive object.

        if self.mass() < other_object.mass(): return False

        distance = mag(self.position - other_object.position)

        # Numerical constant from the Roche equation, depends on the composition of the two bodies
        roche_constant = 2.44 if self.type == ObjectType.SUN or other_object.type == ObjectType.SUN or self.type != other_object.type else 1.44

        return distance < max(self.radius, other_object.radius) * roche_constant * math.cbrt(self.density / other_object.density)

def do_single_simulation():
    second_system_rot = pi/2 # 30 degrees in radians
    if DoingVisuals:
        scene2 = canvas(title='Orbits', caption='Animated Display', center=vector(0,0,0), background=color.black, width=1920, height=1080)

    Sun = SolarObject(ObjectType.SUN, vec(0, 0, 0), vec(0, 0, 0), 695500 * KM, 1408, color.yellow)

    txt = None
    # if DoingVisuals:
    #     txt = label(pos=vec(0, -1e8 * KM, 0), text="")

    # Primary, central list of objects that are to be gravitationally considered in the simulation.
    # Solary system data from https://nssdc.gsfc.nasa.gov/planetary/factsheet/
    BasicSolarSystem = [
        Sun,
        # SolarObject(ObjectType.SUN, vec(0, 200000000 * KM, 0), vec(-10000, 0, 0), 695500 * KM, 1408, color.yellow), # Other sun
        SolarObject(ObjectType.RIGID_BODY, vec(0.387 * AU, 0, 0), vec(0, 47400, 0), 2440 * KM, 5429, color.white), # Mercury

        SolarObject(ObjectType.RIGID_BODY, vec(0.72332 * AU, 0, 0), vec(0, -35000, 0), 6502 * KM, 5243, color.orange), # Venus

        SolarObject(ObjectType.RIGID_BODY, vec(AU, 0, 0), vec(0, 29830, 0), 6390 * KM, 5513, color.green), # Earth
        
        SolarObject(ObjectType.RIGID_BODY, vec(1.524 * AU, 0, 0), vec(0, 24100, 0), 6390 * KM, 3396, color.red), # Mars
    ]

    normal_solar_system = copy.deepcopy(BasicSolarSystem)
    upper_solar_system = copy.deepcopy(BasicSolarSystem)

    ListOfSolarObjects = [

    ]

    # Make adjustments to the two solar systems before pushing them to the main object list
    for obj in normal_solar_system:
        obj.position.z -= 2.5 * AU

        ListOfSolarObjects.append(obj)

    for obj in upper_solar_system:
        obj.position.z = obj.position.x * sin(second_system_rot)
        obj.position.x *= cos(second_system_rot)

        # obj.position.x += 0.5 * AU
        obj.position.z += 3 * AU

        # obj.momentum.z += obj.mass() * -2000

        ListOfSolarObjects.append(obj)

    current_time = 0
    dt = 15 * MINUTE

    for obj in ListOfSolarObjects:
        obj.create_visual()

    def simulate_single_frame():
        "Process and update all objects in `ListOfSolarObjects` according to physics laws"

        # Calculate gravity and apply movement
        for object in ListOfSolarObjects:
            object.net_force = vec(0, 0, 0)
            for other_object in ListOfSolarObjects:
                if object == other_object: continue
                object.net_force += object.gravity_on(other_object)
            
            object.momentum += object.net_force * dt
        
        for object in ListOfSolarObjects:
            object.position += object.momentum / object.mass() * dt

        # Detect collisions and deal with such
        for object in ListOfSolarObjects:
            for other_object in ListOfSolarObjects:
                if object == other_object: continue
                if object.should_merge_with(other_object): # Merge the objects, with the final properties being the weighted averages of the originals
                    og_object_mass = object.mass()

                    object.position = (1/(object.mass() + other_object.mass())) * (object.mass()*object.position + other_object.mass()*other_object.position)
                    object.density = (1/(object.mass() + other_object.mass())) * (object.mass()*object.density + other_object.mass()*other_object.density)
                    object.radius = math.cbrt((3/(4*pi))/((1/og_object_mass) * object.density))

                    object.momentum += other_object.momentum

                    if other_object.type == ObjectType.SUN:
                        object.type = ObjectType.SUN
                    elif other_object.type == ObjectType.GAS_GIANT and object.type == ObjectType.RIGID_BODY:
                        object.type = ObjectType.RIGID_BODY
                    
                    if DoingVisuals:
                        other_object.vpython_display.visible = False # So, there's actually no way to delete a vpython object. Man.
                        other_object.vpython_display.make_trail = False
                        other_object.vpython_display.retain = 0
                        other_object.vpython_display.position = vec(0, 0, 0)
                    other_object.position = vec(0, 0, 0)
                    ListOfSolarObjects.remove(other_object)

    # Main loop
    while True:
        if DoingVisuals:
            rate(120)
        
        for ii in range(150):
            for i in range(1):
                simulate_single_frame()
                current_time += dt
            if DoingVisuals:
                # txt.text = f"{floor(current_time / 86400)} days"
                # txt.text = f"{floor(current_time / (86400*365))} years"

                for object in ListOfSolarObjects:
                    if object.vpython_display.visible:
                        object.vpython_display.pos = object.position

        # print(f"{current_time / (86400*365)} years")
        t = (current_time / (86400*365)) % 2*pi
        scene2.camera.pos = vec(cos(t)*6*AU, 0, sin(t)*6*AU)
        scene2.camera.axis = -scene2.camera.pos

do_single_simulation()