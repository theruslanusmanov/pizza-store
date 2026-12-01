import {useEffect, useState} from "react";

export interface Product {
    id: string,
    name: string
}

export function Main() {
    const [products, setProducts] = useState<Product[]>([]);

    const getProducts = async () => {
        const res = await fetch('http://localhost:8080/api/products');
        const data = await res.json();
        setProducts(data);
    };

    useEffect(() => {
        getProducts();
    }, [])

    return (
        <>
            <h1>Products</h1>
            <ul className="products">
                {products.map(product => (
                    <li key={product.id}>{product.name}</li>
                ))}
            </ul>
        </>
    )
}