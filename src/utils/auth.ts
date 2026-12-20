export async function githubOAuthRequest(baseUrl: string, params: any, { method = "POST", headers = {} } = {}) {
    const { hostname } = new URL(baseUrl);
    const query = new URLSearchParams(params);

    const isGet = method.toUpperCase() === "GET";
    const url = isGet ? `${baseUrl}?${query.toString()}` : baseUrl;

    const response = await fetch(url, {
        method,
        headers: {
            Accept: "application/json",
            ...(isGet ? {} : { "Content-Type": "application/x-www-form-urlencoded" }),
            ...headers,
        },
        ...(isGet ? {} : { body: query }),
    });

    if (!response.ok) {
        throw new Error(
            `Falló la petición OAuth en ${hostname} (${method.toUpperCase()}): HTTP ${response.status} ${response.statusText}`
        );
    }

    return await response.json();
}