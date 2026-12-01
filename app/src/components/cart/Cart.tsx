import "./Cart.css";
import {ProductCard} from "../product/ProductCard.tsx";

export function Cart() {
    const product = {
        id: '1',
        name: 'Pizza'
    }
    return (
        <>
            <h1>Cart</h1>
            <ProductCard product={product}/>
        </>
    )
}