# Image-Based Lighting

---

- So far we have been using point lights to light our scenes
- Image-based lighting uses an environment map to light the scene, providing more realistic and complex lighting compared to point lights.
- The environment map is typically a high dynamic range (HDR) image that captures the lighting information of a real-world scene.
- This allows the scene to be lit with complex lighting that includes subtle color variations and realistic reflections.

### How Image-Based Lighting Works
- The environment map is used to calculate the lighting for each point on the surfaces in the scene.
- This involves sampling the environment map in the direction of the surface normal and integrating the incoming light over the hemisphere above the surface.
- The result is a more accurate representation of how light interacts with the surfaces, including diffuse and specular reflections.
- Image-based lighting is particularly useful for achieving realistic reflections and ambient lighting in scenes where point lights alone would not suffice.